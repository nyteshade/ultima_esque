//! Soft shadow where surfaces crowd together.

use std::f64::consts::PI;

use rules::post::{
  OCCLUSION_RADIUS_METERS, OCCLUSION_RESOLUTION, OCCLUSION_SAMPLES, OCCLUSION_THICKNESS_METERS,
};

use super::post_texture::{
  COVERING_CORNERS, WHOLE_PICTURE_WGSL, covering_pass, covering_pipeline, post_texture, scaled,
};
use crate::narrow::narrow;
use crate::pass_timer::{FrameTiming, SpanPart, TimedPass, writes_of};
use crate::scene::{FRAME_WGSL, FrameUniform};
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;

/// Slices through each point when fewer than thirty places are looked at. Same value as
/// `DIRECTIONS` in three.js's `GTAONode.js` (`SAMPLES < 30 ? 3 : 5`).
const SLICES: u32 = 3;

/// The two steps that work out, at half the picture's size, how much of its light each point
/// keeps: 1 in the open, less in a crease, at the foot of a wall or between a figure's feet.
pub(crate) struct OcclusionPass {
  /// Writes how far ahead each point is, from the picture's depth.
  ahead_pipeline: wgpu::RenderPipeline,
  /// The layout of that pipeline's group 1: the picture's depth.
  depth_layout: wgpu::BindGroupLayout,
  /// Group 1 of it, for the depth buffer the picture now has.
  depth_group: wgpu::BindGroup,
  /// How far ahead each point is, in meters: what the first step draws and the second reads.
  ahead: wgpu::TextureView,
  /// Works out the soft shadow.
  pipeline: wgpu::RenderPipeline,
  /// The layout of that pipeline's group 1: `ahead`.
  ahead_layout: wgpu::BindGroupLayout,
  /// Group 1 of it.
  ahead_group: wgpu::BindGroup,
  /// What the pass draws into, and what the later steps read.
  pub(crate) kept: wgpu::TextureView,
}

impl OcclusionPass {
  /// One value a pixel, 0–1, in eight bits: 256 steps of shadow are finer than the eye
  /// tells apart.
  const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

  /// One distance a pixel, in meters, as a 32-bit float: a 16-bit one could not tell two
  /// surfaces a hand apart at a few hundred meters.
  const AHEAD_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

  /// The pass for a picture `size` pixels wide and high whose depth is `depth`.
  pub(crate) fn new(
    device: &wgpu::Device,
    frame: &FrameUniform,
    depth: &wgpu::TextureView,
    size: (u32, u32),
  ) -> Self {
    let mut constants = vec![ShadowMaps::count_constant()];

    constants.extend([
      WgslConstant::F32("PI", narrow(PI)),
      WgslConstant::F32("OCCLUSION_RADIUS", narrow(OCCLUSION_RADIUS_METERS)),
      WgslConstant::F32("OCCLUSION_THICKNESS", narrow(OCCLUSION_THICKNESS_METERS)),
    ]);
    constants.extend(
      [
        ("OCCLUSION_SLICES", SLICES),
        // As many steps along each slice as share the places looked at among the slices,
        // rounded up: `Math.ceil(SAMPLES / DIRECTIONS)` in GTAONode.js.
        ("OCCLUSION_STEPS", OCCLUSION_SAMPLES.div_ceil(SLICES)),
      ]
      .map(|(name, count)| WgslConstant::I32(name, count)),
    );

    let shader = shader_module(
      device,
      "occlusion shader",
      &constants,
      &[
        FRAME_WGSL,
        WHOLE_PICTURE_WGSL,
        include_str!("occlusion.wgsl"),
      ],
    );
    let ahead_shader = shader_module(
      device,
      "occlusion depth shader",
      &[ShadowMaps::count_constant()],
      &[
        FRAME_WGSL,
        WHOLE_PICTURE_WGSL,
        include_str!("occlusion_depth.wgsl"),
      ],
    );
    let texture_layout = |label, sample_type, multisampled| {
      device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &[wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled,
          },
          count: None,
        }],
      })
    };
    let depth_layout = texture_layout(
      "occlusion depth layout",
      wgpu::TextureSampleType::Depth,
      true,
    );
    // Read texel by texel, never blended: a 32-bit float picture cannot be on every GPU.
    let ahead_layout = texture_layout(
      "occlusion ahead layout",
      wgpu::TextureSampleType::Float { filterable: false },
      false,
    );
    let ahead = Self::ahead_target(device, size);

    Self {
      ahead_pipeline: covering_pipeline(
        device,
        "occlusion depth pipeline",
        &ahead_shader,
        &[Some(&frame.layout), Some(&depth_layout)],
        Self::AHEAD_FORMAT,
      ),
      pipeline: covering_pipeline(
        device,
        "occlusion pipeline",
        &shader,
        &[Some(&frame.layout), Some(&ahead_layout)],
        Self::FORMAT,
      ),
      depth_group: Self::texture_group(device, &depth_layout, depth),
      depth_layout,
      ahead_group: Self::texture_group(device, &ahead_layout, &ahead),
      ahead_layout,
      ahead,
      kept: Self::target(device, size),
    }
  }

  /// Group 1 of either step: the one picture it reads.
  fn texture_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
  ) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("occlusion source"),
      layout,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::TextureView(view),
      }],
    })
  }

  /// The half-size picture of distances, for a full picture of `size`.
  fn ahead_target(device: &wgpu::Device, (width, height): (u32, u32)) -> wgpu::TextureView {
    post_texture(
      device,
      "distance ahead",
      Self::AHEAD_FORMAT,
      (
        scaled(width, OCCLUSION_RESOLUTION),
        scaled(height, OCCLUSION_RESOLUTION),
      ),
    )
  }

  /// The picture the pass draws into, for a full picture of `size`.
  fn target(device: &wgpu::Device, (width, height): (u32, u32)) -> wgpu::TextureView {
    post_texture(
      device,
      "soft shadow",
      Self::FORMAT,
      (
        scaled(width, OCCLUSION_RESOLUTION),
        scaled(height, OCCLUSION_RESOLUTION),
      ),
    )
  }

  /// Follows the picture to a new size and a new depth buffer.
  pub(crate) fn resize(
    &mut self,
    device: &wgpu::Device,
    depth: &wgpu::TextureView,
    size: (u32, u32),
  ) {
    self.depth_group = Self::texture_group(device, &self.depth_layout, depth);
    self.ahead = Self::ahead_target(device, size);
    self.ahead_group = Self::texture_group(device, &self.ahead_layout, &self.ahead);
    self.kept = Self::target(device, size);
  }

  /// Records the two steps. `frame` is the frame's group 0.
  pub(crate) fn draw(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    frame: &FrameUniform,
    timing: Option<&FrameTiming<'_>>,
  ) {
    {
      let mut pass = covering_pass(
        encoder,
        "occlusion depth pass",
        &self.ahead,
        writes_of(timing, TimedPass::Occlusion, SpanPart::First),
      );

      pass.set_pipeline(&self.ahead_pipeline);
      pass.set_bind_group(0, &frame.bind_group, &[]);
      pass.set_bind_group(1, &self.depth_group, &[]);
      pass.draw(0..COVERING_CORNERS, 0..1);
    }

    let mut pass = covering_pass(
      encoder,
      "occlusion pass",
      &self.kept,
      writes_of(timing, TimedPass::Occlusion, SpanPart::Last),
    );

    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(0, &frame.bind_group, &[]);
    pass.set_bind_group(1, &self.ahead_group, &[]);
    pass.draw(0..COVERING_CORNERS, 0..1);
  }
}
