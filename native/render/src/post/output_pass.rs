//! The picture as the screen shows it.

use rules::post::{
  OCCLUSION_FLOOR, OCCLUSION_SPAN, VIGNETTE_FROM, VIGNETTE_FULL, VIGNETTE_STRENGTH,
};

use super::dither::{DITHER_WGSL, dither_constants};
use super::post_texture::{
  COVERING_CORNERS, WHOLE_PICTURE_WGSL, covering_pass, covering_pipeline, picture_entry,
  post_sampler, sampler_entry,
};
use super::tone_curve::tone_curve_constants;
use super::veil::veil_constants;
use crate::gpu::Gpu;
use crate::narrow::narrow;
use crate::pass_timer::{FrameTiming, SpanPart, TimedPass, writes_of};
use crate::shader_source::{WgslConstant, shader_module};
use crate::srgb::SRGB_WGSL;

/// What the pass is told each frame, laid out exactly as its uniform buffer stores it. The
/// field must match `Output` in output.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct OutputValues {
  /// How far the picture is faded to the veil, 0 clear to 1 dark, then three unused 0s.
  veil: [f32; 4],
}

/// The last pass of a frame: soft shadow laid on the lit picture, the glow added, the
/// corners darkened, the tone curve applied, the whole faded toward the veil and the steps of the target's colours hidden
/// by a grain, drawn into the window or the picture file.
pub(crate) struct OutputPass {
  /// The shader and state of the pass.
  pipeline: wgpu::RenderPipeline,
  /// The layout of its group 0.
  layout: wgpu::BindGroupLayout,
  /// Blends between texels.
  sampler: wgpu::Sampler,
  /// What the pass is told each frame: how far the picture is faded. Clear until told.
  values: wgpu::Buffer,
  /// Group 0, for the pictures there now are.
  group: wgpu::BindGroup,
}

impl OutputPass {
  /// The pass that draws into a target of `format`, reading the lit `picture`, the soft
  /// shadow `kept` and the `glow`.
  pub(crate) fn new(
    gpu: &Gpu,
    format: wgpu::TextureFormat,
    picture: &wgpu::TextureView,
    kept: &wgpu::TextureView,
    glow: &wgpu::TextureView,
  ) -> Self {
    let device = &gpu.device;
    let mut constants = tone_curve_constants();

    constants.extend(dither_constants(format));
    constants.extend(veil_constants());
    constants.extend([
      WgslConstant::F32("OCCLUSION_FLOOR", narrow(OCCLUSION_FLOOR)),
      WgslConstant::F32("OCCLUSION_SPAN", narrow(OCCLUSION_SPAN)),
      WgslConstant::F32("VIGNETTE_FROM", narrow(VIGNETTE_FROM)),
      WgslConstant::F32("VIGNETTE_FULL", narrow(VIGNETTE_FULL)),
      WgslConstant::F32("VIGNETTE_STRENGTH", narrow(VIGNETTE_STRENGTH)),
    ]);

    let shader = shader_module(
      device,
      "output shader",
      &constants,
      &[
        WHOLE_PICTURE_WGSL,
        SRGB_WGSL,
        DITHER_WGSL,
        include_str!("output.wgsl"),
      ],
    );
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("output layout"),
      entries: &[
        picture_entry(0),
        picture_entry(1),
        picture_entry(2),
        sampler_entry(3),
        wgpu::BindGroupLayoutEntry {
          binding: 4,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
          },
          count: None,
        },
      ],
    });
    let sampler = post_sampler(device);
    // wgpu hands a new buffer over full of zeros: a picture not faded at all.
    let values = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("output values"),
      size: size_of::<OutputValues>() as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });

    Self {
      pipeline: covering_pipeline(device, "output pipeline", &shader, &[Some(&layout)], format),
      group: Self::group(device, &layout, &sampler, &values, picture, kept, glow),
      layout,
      sampler,
      values,
    }
  }

  /// Group 0 for one set of pictures.
  fn group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    values: &wgpu::Buffer,
    picture: &wgpu::TextureView,
    kept: &wgpu::TextureView,
    glow: &wgpu::TextureView,
  ) -> wgpu::BindGroup {
    let view = |binding, view| wgpu::BindGroupEntry {
      binding,
      resource: wgpu::BindingResource::TextureView(view),
    };

    device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("output"),
      layout,
      entries: &[
        view(0, picture),
        view(1, kept),
        view(2, glow),
        wgpu::BindGroupEntry {
          binding: 3,
          resource: wgpu::BindingResource::Sampler(sampler),
        },
        wgpu::BindGroupEntry {
          binding: 4,
          resource: values.as_entire_binding(),
        },
      ],
    })
  }

  /// Follows the picture to a new size, with its new pictures.
  pub(crate) fn resize(
    &mut self,
    device: &wgpu::Device,
    picture: &wgpu::TextureView,
    kept: &wgpu::TextureView,
    glow: &wgpu::TextureView,
  ) {
    self.group = Self::group(
      device,
      &self.layout,
      &self.sampler,
      &self.values,
      picture,
      kept,
      glow,
    );
  }

  /// Sets how far the next frame's picture is faded to the veil a crossing between two
  /// gates passes through: 0 clear, 1 dark. Anything else is held between the two, and
  /// what is not a number is clear.
  pub(crate) fn fade(&self, queue: &wgpu::Queue, dark: f64) {
    // `clamp` hands back what is not a number as it is.
    let dark = if dark.is_nan() { 0.0 } else { dark };
    let values = OutputValues {
      veil: [narrow(dark.clamp(0.0, 1.0)), 0.0, 0.0, 0.0],
    };

    queue.write_buffer(&self.values, 0, bytemuck::bytes_of(&values));
  }

  /// Begins the pass into `target` and draws the picture. The pass is handed back so that
  /// the overlay can be drawn over the picture before it ends.
  pub(crate) fn begin<'encoder>(
    &self,
    encoder: &'encoder mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    timing: Option<&FrameTiming<'_>>,
  ) -> wgpu::RenderPass<'encoder> {
    let mut pass = covering_pass(
      encoder,
      "output pass",
      target,
      writes_of(timing, TimedPass::Output, SpanPart::Whole),
    );

    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(0, &self.group, &[]);
    pass.draw(0..COVERING_CORNERS, 0..1);

    pass
  }
}
