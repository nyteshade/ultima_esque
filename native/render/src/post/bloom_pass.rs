//! The glow round what is very bright.

use rules::post::{BLOOM_RADIUS, BLOOM_STRENGTH, BLOOM_THRESHOLD, OCCLUSION_FLOOR, OCCLUSION_SPAN};

use super::bloom_kernel::BloomKernel;
use super::bloom_targets::BloomTargets;
use super::post_texture::{
  COVERING_CORNERS, WHOLE_PICTURE_WGSL, covering_pass, covering_pipeline, picture_entry,
  post_sampler, sampler_entry,
};
use crate::narrow::narrow;
use crate::pass_timer::{FrameTiming, SpanPart, TimedPass, writes_of};
use crate::shader_source::{WgslConstant, shader_module};

/// How much brighter than the threshold a thing must be to glow in full. Same value as
/// `smoothWidth` in three.js's `BloomNode.js`.
const KNEE: f64 = 0.01;

/// How much each of red, green and blue counts toward how bright a colour looks. Same values
/// as `REC709_LUMINANCE_COEFFICIENTS` in three.js's `ColorManagement.js`.
pub(super) const LUMINANCE: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// What one blur is told, laid out as its uniform buffer stores it. Must match `Blur` in
/// bloom_blur.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct BlurValues {
  /// One texel along the line of the blur, the middle texel's weight, the number of pairs.
  line: [f32; 4],
  /// Each pair's distance out and weight, then two unused 0s.
  pairs: [[f32; 4]; BloomKernel::MOST_PAIRS],
}

/// One blur: the pipeline's group for its source and its line, and where it draws.
struct BlurStep {
  /// Group 0: the source, the sampler and the blur's values.
  group: wgpu::BindGroup,
  /// The picture it draws into.
  target: wgpu::TextureView,
}

/// The glow, as three.js's `BloomNode` makes it and the browser version's post.js asks for
/// it: what is brighter than a threshold is kept at half the picture's size, blurred at
/// five sizes each half the one before, and the five are added together.
pub(crate) struct BloomPass {
  /// Keeps what is bright enough to glow.
  bright_pipeline: wgpu::RenderPipeline,
  /// The layout of that pipeline's group 0.
  bright_layout: wgpu::BindGroupLayout,
  /// Blurs along one line.
  blur_pipeline: wgpu::RenderPipeline,
  /// The layout of that pipeline's group 0.
  blur_layout: wgpu::BindGroupLayout,
  /// Adds the five sizes together.
  mix_pipeline: wgpu::RenderPipeline,
  /// The layout of that pipeline's group 0.
  mix_layout: wgpu::BindGroupLayout,
  /// Blends between texels.
  sampler: wgpu::Sampler,
  /// Group 0 of the first step, for the pictures there now are.
  bright_group: wgpu::BindGroup,
  /// The ten blurs, in the order they run.
  blurs: Vec<BlurStep>,
  /// Group 0 of the last step.
  mix_group: wgpu::BindGroup,
  /// The pictures.
  targets: BloomTargets,
}

impl BloomPass {
  /// The pass for a picture of `size` pixels, reading the lit `picture` and the soft
  /// shadow `kept`.
  pub(crate) fn new(
    device: &wgpu::Device,
    picture: &wgpu::TextureView,
    kept: &wgpu::TextureView,
    size: (u32, u32),
  ) -> Self {
    let module = |label, constants: &[WgslConstant], own: &str| {
      shader_module(device, label, constants, &[WHOLE_PICTURE_WGSL, own])
    };
    let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries,
      })
    };
    let bright_layout = layout(
      "glow source layout",
      &[picture_entry(0), picture_entry(1), sampler_entry(2)],
    );
    let blur_layout = layout(
      "glow blur layout",
      &[
        picture_entry(0),
        sampler_entry(1),
        wgpu::BindGroupLayoutEntry {
          binding: 2,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
          },
          count: None,
        },
      ],
    );
    let mix_layout = layout(
      "glow mix layout",
      &[
        picture_entry(0),
        picture_entry(1),
        picture_entry(2),
        picture_entry(3),
        picture_entry(4),
        sampler_entry(5),
      ],
    );
    let bright_shader = module(
      "glow source shader",
      &[
        WgslConstant::F32("OCCLUSION_FLOOR", narrow(OCCLUSION_FLOOR)),
        WgslConstant::F32("OCCLUSION_SPAN", narrow(OCCLUSION_SPAN)),
        WgslConstant::F32("BLOOM_THRESHOLD", narrow(BLOOM_THRESHOLD)),
        WgslConstant::F32("BLOOM_KNEE", narrow(KNEE)),
        WgslConstant::Vec3("LUMINANCE", LUMINANCE),
      ],
      include_str!("bloom_bright.wgsl"),
    );
    let blur_shader = module(
      "glow blur shader",
      // Eleven pairs: the count fits any integer type.
      &[WgslConstant::I32(
        "BLOOM_MOST_PAIRS",
        u32::try_from(BloomKernel::MOST_PAIRS).unwrap_or(1),
      )],
      include_str!("bloom_blur.wgsl"),
    );
    let mix_shader = module(
      "glow mix shader",
      &[WgslConstant::Floats(
        "BLOOM_WEIGHTS",
        BloomKernel::mix_weights(BLOOM_STRENGTH, BLOOM_RADIUS).to_vec(),
      )],
      include_str!("bloom_mix.wgsl"),
    );
    let pipeline = |label, shader, group_layout| {
      covering_pipeline(
        device,
        label,
        shader,
        &[Some(group_layout)],
        BloomTargets::FORMAT,
      )
    };
    let sampler = post_sampler(device);
    let targets = BloomTargets::new(device, size);
    let (bright_group, blurs, mix_group) = Self::groups(
      device,
      (&bright_layout, &blur_layout, &mix_layout),
      &sampler,
      &targets,
      (picture, kept),
    );

    Self {
      bright_pipeline: pipeline("glow source pipeline", &bright_shader, &bright_layout),
      blur_pipeline: pipeline("glow blur pipeline", &blur_shader, &blur_layout),
      mix_pipeline: pipeline("glow mix pipeline", &mix_shader, &mix_layout),
      bright_layout,
      blur_layout,
      mix_layout,
      sampler,
      bright_group,
      blurs,
      mix_group,
      targets,
    }
  }

  /// The glow, for the output step to read: the five sizes added together.
  pub(crate) fn glow(&self) -> Option<&wgpu::TextureView> {
    // Mixed into the largest size's first picture, which is free again by then, as three.js
    // does.
    self.targets.levels.first().map(|level| &level.across)
  }

  /// The bind groups of every step, for one set of pictures.
  fn groups(
    device: &wgpu::Device,
    (bright_layout, blur_layout, mix_layout): (
      &wgpu::BindGroupLayout,
      &wgpu::BindGroupLayout,
      &wgpu::BindGroupLayout,
    ),
    sampler: &wgpu::Sampler,
    targets: &BloomTargets,
    (picture, kept): (&wgpu::TextureView, &wgpu::TextureView),
  ) -> (wgpu::BindGroup, Vec<BlurStep>, wgpu::BindGroup) {
    let view = |binding, view| wgpu::BindGroupEntry {
      binding,
      resource: wgpu::BindingResource::TextureView(view),
    };
    let sampled = |binding| wgpu::BindGroupEntry {
      binding,
      resource: wgpu::BindingResource::Sampler(sampler),
    };
    let bright_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("glow source"),
      layout: bright_layout,
      entries: &[view(0, picture), view(1, kept), sampled(2)],
    });
    let mut blurs = Vec::new();
    let mut source = &targets.bright;

    for (level, radius) in targets.levels.iter().zip(BloomKernel::RADII) {
      let kernel = BloomKernel::of(radius);
      let (width, height) = level.size;
      // Across first, then down, each one texel of this size's picture at a time.
      let lines = [
        ([1.0 / f64::from(width), 0.0], source, &level.across),
        ([0.0, 1.0 / f64::from(height)], &level.across, &level.down),
      ];

      for ([across, down], from, into) in lines {
        let mut pairs = [[0.0; 4]; BloomKernel::MOST_PAIRS];

        for (stored, [out, weight]) in pairs.iter_mut().zip(&kernel.pairs) {
          *stored = [narrow(*out), narrow(*weight), 0.0, 0.0];
        }

        let values = BlurValues {
          line: [
            narrow(across),
            narrow(down),
            narrow(kernel.center),
            // At most eleven pairs, which a float holds exactly.
            narrow(f64::from(u32::try_from(kernel.pairs.len()).unwrap_or(0))),
          ],
          pairs,
        };
        let uniform = wgpu::util::DeviceExt::create_buffer_init(
          device,
          &wgpu::util::BufferInitDescriptor {
            label: Some("glow blur"),
            contents: bytemuck::bytes_of(&values),
            usage: wgpu::BufferUsages::UNIFORM,
          },
        );

        blurs.push(BlurStep {
          group: device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glow blur"),
            layout: blur_layout,
            entries: &[
              view(0, from),
              sampled(1),
              wgpu::BindGroupEntry {
                binding: 2,
                resource: uniform.as_entire_binding(),
              },
            ],
          }),
          target: into.clone(),
        });
      }

      source = &level.down;
    }

    let mut mix_entries: Vec<wgpu::BindGroupEntry<'_>> = (0..)
      .zip(&targets.levels)
      .map(|(binding, level)| view(binding, &level.down))
      .collect();

    // Five sizes: the count fits any integer type.
    mix_entries.push(sampled(u32::try_from(targets.levels.len()).unwrap_or(0)));

    let mix_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("glow mix"),
      layout: mix_layout,
      entries: &mix_entries,
    });

    (bright_group, blurs, mix_group)
  }

  /// Follows the picture to a new size, with its new lit `picture` and soft shadow `kept`.
  pub(crate) fn resize(
    &mut self,
    device: &wgpu::Device,
    picture: &wgpu::TextureView,
    kept: &wgpu::TextureView,
    size: (u32, u32),
  ) {
    self.targets = BloomTargets::new(device, size);
    (self.bright_group, self.blurs, self.mix_group) = Self::groups(
      device,
      (&self.bright_layout, &self.blur_layout, &self.mix_layout),
      &self.sampler,
      &self.targets,
      (picture, kept),
    );
  }

  /// Records the glow's passes: the bright parts, the ten blurs, and the mix.
  pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, timing: Option<&FrameTiming<'_>>) {
    let Some(glow) = self.glow() else {
      return;
    };

    {
      let mut pass = covering_pass(
        encoder,
        "glow source pass",
        &self.targets.bright,
        writes_of(timing, TimedPass::Bloom, SpanPart::First),
      );

      pass.set_pipeline(&self.bright_pipeline);
      pass.set_bind_group(0, &self.bright_group, &[]);
      pass.draw(0..COVERING_CORNERS, 0..1);
    }

    for blur in &self.blurs {
      let mut pass = covering_pass(
        encoder,
        "glow blur pass",
        &blur.target,
        writes_of(timing, TimedPass::Bloom, SpanPart::Middle),
      );

      pass.set_pipeline(&self.blur_pipeline);
      pass.set_bind_group(0, &blur.group, &[]);
      pass.draw(0..COVERING_CORNERS, 0..1);
    }

    let mut pass = covering_pass(
      encoder,
      "glow mix pass",
      glow,
      writes_of(timing, TimedPass::Bloom, SpanPart::Last),
    );

    pass.set_pipeline(&self.mix_pipeline);
    pass.set_bind_group(0, &self.mix_group, &[]);
    pass.draw(0..COVERING_CORNERS, 0..1);
  }
}
