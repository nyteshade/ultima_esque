//! The two pipelines the ground is drawn with.

use crate::scene::{
  DepthBuffer, FRAME_WGSL, FrameUniform, GLOSSY_WGSL, HdrTarget, LIT_WGSL, gloss_constants,
};
use crate::shader_source::shader_module;
use crate::shadow::{CASTER_WGSL, ShadowMaps};
use crate::terrain::grain::{GrainGroup, grain_constants};
use crate::terrain::ground_glow::glow_constant;
use crate::terrain::shore_constants::shore_constants;
use crate::terrain::terrain_vertex::TerrainVertex;
use crate::water::{SEA_WGSL, SeaFigures, SeaGroup, sea_constants};
use crate::weather::wet_constants;

/// Where a chunk's north-west corner is relative to the camera's place on the map, in meters:
/// east, up (always 0) and south. One per built chunk in view, laid out as the instance
/// buffer stores it.
pub(super) type ChunkOffset = [f32; 3];

/// Where a [`ChunkOffset`] goes in the shaders. The location must match `chunk_offset` in
/// terrain.wgsl and terrain_shadow.wgsl.
const OFFSET_ATTRIBUTES: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![4 => Float32x3];

/// The two vertex buffers every ground pipeline reads: a chunk's vertices, and one offset
/// per chunk.
fn vertex_buffers() -> [Option<wgpu::VertexBufferLayout<'static>>; 2] {
  [
    Some(wgpu::VertexBufferLayout {
      array_stride: size_of::<TerrainVertex>() as wgpu::BufferAddress,
      step_mode: wgpu::VertexStepMode::Vertex,
      attributes: &TerrainVertex::ATTRIBUTES,
    }),
    Some(wgpu::VertexBufferLayout {
      array_stride: size_of::<ChunkOffset>() as wgpu::BufferAddress,
      step_mode: wgpu::VertexStepMode::Instance,
      attributes: &OFFSET_ATTRIBUTES,
    }),
  ]
}

/// The pipeline that draws the ground into the picture, lit and shadowed, with its `grain`
/// laid over it and the shore of the sea `figures` describes: its foam, its damp sand and
/// the light on its bed.
pub(super) fn picture_pipeline(
  device: &wgpu::Device,
  frame: &FrameUniform,
  sea: &SeaGroup,
  grain: &GrainGroup,
  figures: &SeaFigures,
) -> wgpu::RenderPipeline {
  let mut constants = ShadowMaps::wgsl_constants();

  constants.extend(gloss_constants());
  constants.extend(sea_constants(figures));
  constants.extend(shore_constants(figures));
  constants.extend(grain_constants(figures.map_meters));
  constants.push(glow_constant());
  constants.extend(wet_constants());

  let shader = shader_module(
    device,
    "terrain shader",
    &constants,
    &[
      FRAME_WGSL,
      LIT_WGSL,
      GLOSSY_WGSL,
      SEA_WGSL,
      include_str!("../terrain.wgsl"),
    ],
  );
  let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
    label: Some("terrain layout"),
    bind_group_layouts: &[Some(&frame.layout), Some(&sea.layout), Some(&grain.layout)],
    immediate_size: 0,
  });

  device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some("terrain pipeline"),
    layout: Some(&layout),
    vertex: wgpu::VertexState {
      module: &shader,
      entry_point: Some("vs_main"),
      compilation_options: wgpu::PipelineCompilationOptions::default(),
      buffers: &vertex_buffers(),
    },
    fragment: Some(wgpu::FragmentState {
      module: &shader,
      entry_point: Some("fs_main"),
      compilation_options: wgpu::PipelineCompilationOptions::default(),
      targets: &[Some(HdrTarget::FORMAT.into())],
    }),
    // The ground is seen from above only: `chunk_index` winds every triangle
    // counter-clockwise seen from above, so the underside is left out.
    primitive: wgpu::PrimitiveState {
      front_face: wgpu::FrontFace::Ccw,
      cull_mode: Some(wgpu::Face::Back),
      ..Default::default()
    },
    depth_stencil: Some(DepthBuffer::nearer_wins()),
    multisample: HdrTarget::multisample(),
    multiview_mask: None,
    cache: None,
  })
}

/// The pipeline that draws the ground into a shadow map: depth only, and only the slopes
/// that are turned away from the sun.
pub(super) fn shadow_pipeline(device: &wgpu::Device, shadows: &ShadowMaps) -> wgpu::RenderPipeline {
  let shader = shader_module(
    device,
    "terrain shadow shader",
    &[],
    &[CASTER_WGSL, include_str!("../terrain_shadow.wgsl")],
  );
  let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
    label: Some("terrain shadow layout"),
    bind_group_layouts: &[Some(&shadows.caster_layout)],
    immediate_size: 0,
  });

  device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some("terrain shadow pipeline"),
    layout: Some(&layout),
    vertex: wgpu::VertexState {
      module: &shader,
      entry_point: Some("vs_main"),
      compilation_options: wgpu::PipelineCompilationOptions::default(),
      buffers: &vertex_buffers(),
    },
    fragment: None,
    primitive: ShadowMaps::caster_faces(),
    depth_stencil: Some(ShadowMaps::caster_depth()),
    multisample: wgpu::MultisampleState::default(),
    multiview_mask: None,
    cache: None,
  })
}
