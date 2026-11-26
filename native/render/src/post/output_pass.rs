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
use crate::narrow::narrow;
use crate::pass_timer::{FrameTiming, SpanPart, TimedPass, writes_of};
use crate::shader_source::{WgslConstant, shader_module};
use crate::srgb::SRGB_WGSL;

/// The last pass of a frame: soft shadow laid on the lit picture, the glow added, the
/// corners darkened, the tone curve applied and the steps of the target's colours hidden
/// by a grain, drawn into the window or the picture file.
pub(crate) struct OutputPass {
  /// The shader and state of the pass.
  pipeline: wgpu::RenderPipeline,
  /// The layout of its group 0.
  layout: wgpu::BindGroupLayout,
  /// Blends between texels.
  sampler: wgpu::Sampler,
  /// Group 0, for the pictures there now are.
  group: wgpu::BindGroup,
}

impl OutputPass {
  /// The pass that draws into a target of `format`, reading the lit `picture`, the soft
  /// shadow `kept` and the `glow`.
  pub(crate) fn new(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    picture: &wgpu::TextureView,
    kept: &wgpu::TextureView,
    glow: &wgpu::TextureView,
  ) -> Self {
    let mut constants = tone_curve_constants();

    constants.extend(dither_constants(format));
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
      ],
    });
    let sampler = post_sampler(device);

    Self {
      pipeline: covering_pipeline(device, "output pipeline", &shader, &[Some(&layout)], format),
      group: Self::group(device, &layout, &sampler, picture, kept, glow),
      layout,
      sampler,
    }
  }

  /// Group 0 for one set of pictures.
  fn group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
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
    self.group = Self::group(device, &self.layout, &self.sampler, picture, kept, glow);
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
