//! The three pipelines of the water's pass.

use crate::scene::{
  DepthBuffer, FRAME_WGSL, FrameUniform, GLOSSY_WGSL, HdrTarget, LIT_WGSL, gloss_constants,
};
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;
use crate::water::bubble_instance::BubbleInstance;
use crate::water::ring_instance::RingInstance;
use crate::water::sea_constants::sea_constants;
use crate::water::sea_figures::SeaFigures;
use crate::water::sea_group::{SEA_WGSL, SeaGroup};
use crate::water::water_constants::{bubble_constants, ring_constants, water_constants};

/// What one of the water's pipelines differs from the others by.
struct Drawn<'pipeline> {
  /// The pipeline's name in a graphics debugger.
  label: &'static str,
  /// Its shader.
  shader: &'pipeline wgpu::ShaderModule,
  /// The groups its shader reads.
  groups: &'pipeline [Option<&'pipeline wgpu::BindGroupLayout>],
  /// Its vertex buffers: the mesh, then the instances if it has any.
  buffers: &'pipeline [Option<wgpu::VertexBufferLayout<'pipeline>>],
  /// Which faces are left out, if any.
  cull_mode: Option<wgpu::Face>,
  /// How what it draws is put over what is there.
  blend: wgpu::BlendState,
}

/// A pipeline that draws into the picture over what is there, hidden by what is nearer but
/// leaving the depth as it was.
fn pipeline(device: &wgpu::Device, drawn: &Drawn<'_>) -> wgpu::RenderPipeline {
  let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
    label: Some(drawn.label),
    bind_group_layouts: drawn.groups,
    immediate_size: 0,
  });

  device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some(drawn.label),
    layout: Some(&layout),
    vertex: wgpu::VertexState {
      module: drawn.shader,
      entry_point: Some("vs_main"),
      compilation_options: wgpu::PipelineCompilationOptions::default(),
      buffers: drawn.buffers,
    },
    fragment: Some(wgpu::FragmentState {
      module: drawn.shader,
      entry_point: Some("fs_main"),
      compilation_options: wgpu::PipelineCompilationOptions::default(),
      targets: &[Some(wgpu::ColorTargetState {
        format: HdrTarget::FORMAT,
        blend: Some(drawn.blend),
        write_mask: wgpu::ColorWrites::ALL,
      })],
    }),
    primitive: wgpu::PrimitiveState {
      front_face: wgpu::FrontFace::Ccw,
      cull_mode: drawn.cull_mode,
      ..Default::default()
    },
    depth_stencil: Some(DepthBuffer::seen_through()),
    multisample: HdrTarget::multisample(),
    multiview_mask: None,
    cache: None,
  })
}

/// The layout of a mesh's corners, each of `N` floats, at location 0.
fn corners<const N: usize>(
  attributes: &[wgpu::VertexAttribute; 1],
) -> Option<wgpu::VertexBufferLayout<'_>> {
  Some(wgpu::VertexBufferLayout {
    array_stride: size_of::<[f32; N]>() as wgpu::BufferAddress,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes,
  })
}

/// The layout of one instance of `T` a mesh is drawn for.
fn instances<T>(attributes: &[wgpu::VertexAttribute]) -> Option<wgpu::VertexBufferLayout<'_>> {
  Some(wgpu::VertexBufferLayout {
    array_stride: size_of::<T>() as wgpu::BufferAddress,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes,
  })
}

/// The constants a shader lit through glossy.wgsl needs, with its own `own` after them.
fn glossy_constants(own: Vec<WgslConstant>) -> Vec<WgslConstant> {
  let mut constants = ShadowMaps::wgsl_constants();

  constants.extend(gloss_constants());
  constants.extend(own);

  constants
}

/// The pipeline that draws the surface of the sea `figures` describes: both faces, since it
/// is seen from below too, laid over the seabed by how much it hides.
pub(super) fn surface_pipeline(
  device: &wgpu::Device,
  frame: &FrameUniform,
  sea: &SeaGroup,
  figures: &SeaFigures,
) -> wgpu::RenderPipeline {
  let shader = shader_module(
    device,
    "water shader",
    &glossy_constants([sea_constants(figures), water_constants(figures)].concat()),
    &[
      FRAME_WGSL,
      LIT_WGSL,
      GLOSSY_WGSL,
      SEA_WGSL,
      include_str!("../water.wgsl"),
    ],
  );

  pipeline(
    device,
    &Drawn {
      label: "water pipeline",
      shader: &shader,
      groups: &[Some(&frame.layout), Some(&sea.layout)],
      buffers: &[corners::<2>(&wgpu::vertex_attr_array![0 => Float32x2])],
      cull_mode: None,
      blend: wgpu::BlendState::ALPHA_BLENDING,
    },
  )
}

/// The pipeline that draws a diver's bubbles: the outside of each ball, laid over what is
/// behind it by how much it hides.
pub(super) fn bubble_pipeline(device: &wgpu::Device, frame: &FrameUniform) -> wgpu::RenderPipeline {
  let shader = shader_module(
    device,
    "bubble shader",
    &glossy_constants(bubble_constants()),
    &[
      FRAME_WGSL,
      LIT_WGSL,
      GLOSSY_WGSL,
      include_str!("../bubbles.wgsl"),
    ],
  );

  pipeline(
    device,
    &Drawn {
      label: "bubble pipeline",
      shader: &shader,
      groups: &[Some(&frame.layout)],
      buffers: &[
        corners::<3>(&wgpu::vertex_attr_array![0 => Float32x3]),
        instances::<BubbleInstance>(&BubbleInstance::ATTRIBUTES),
      ],
      cull_mode: Some(wgpu::Face::Back),
      blend: wgpu::BlendState::ALPHA_BLENDING,
    },
  )
}

/// The pipeline that draws the rings on the water of the sea `figures` describes: both
/// faces of each band, added to what is there as light.
pub(super) fn ring_pipeline(
  device: &wgpu::Device,
  frame: &FrameUniform,
  sea: &SeaGroup,
  figures: &SeaFigures,
) -> wgpu::RenderPipeline {
  let mut constants = vec![ShadowMaps::count_constant()];

  constants.extend(sea_constants(figures));
  constants.extend(ring_constants());

  let shader = shader_module(
    device,
    "ring shader",
    &constants,
    &[FRAME_WGSL, SEA_WGSL, include_str!("../rings.wgsl")],
  );

  pipeline(
    device,
    &Drawn {
      label: "ring pipeline",
      shader: &shader,
      groups: &[Some(&frame.layout), Some(&sea.layout)],
      buffers: &[
        corners::<2>(&wgpu::vertex_attr_array![0 => Float32x2]),
        instances::<RingInstance>(&RingInstance::ATTRIBUTES),
      ],
      cull_mode: None,
      blend: wgpu::BlendState::ADDITIVE,
    },
  )
}
