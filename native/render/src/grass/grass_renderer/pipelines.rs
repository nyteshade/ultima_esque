//! The pipeline ground cover is drawn with, and what it is told each frame.

use crate::grass::clump_vertex::ClumpVertex;
use crate::grass::cover_instance::CoverInstance;
use rules::grass::GrassCell;

use crate::grass::grass_constants::grass_constants;
use crate::scene::{
  DepthBuffer, FRAME_WGSL, FrameUniform, GLOSSY_WGSL, HdrTarget, LIT_WGSL, gloss_constants,
};
use crate::shader_source::shader_module;
use crate::shadow::ShadowMaps;

/// What the shader is told of one frame, laid out exactly as the uniform buffer stores it.
/// The fields and their order must match `Grass` in grass.wgsl, where each is described.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct GrassValues {
  /// Where ground cover grows round, in meters east and south of the camera's place on
  /// the map; 1 when the avatar stands there and 0 when not; then an unused 0.
  pub(super) focus: [f32; 4],
  /// The column and row of the cell the camera's place is in, then how many cells the map
  /// is across and down.
  pub(super) camera_cell: [f32; 4],
  /// The camera's place, in meters east and south of its cell's corner, then two unused
  /// 0s.
  pub(super) within: [f32; 4],
}

/// The pipeline ground cover is drawn with and the group that tells it of the frame.
pub(super) struct GrassPipeline {
  /// Into the picture: both faces of every blade, nothing left out.
  pub(super) pipeline: wgpu::RenderPipeline,
  /// Group 1: this frame's [`GrassValues`].
  pub(super) bind_group: wgpu::BindGroup,
  /// The buffer the frame's values are written to.
  pub(super) values: wgpu::Buffer,
}

impl GrassPipeline {
  /// Builds the pipeline and its group.
  pub(super) fn new(device: &wgpu::Device, frame: &FrameUniform, cell: GrassCell) -> Self {
    let mut constants = ShadowMaps::wgsl_constants();

    constants.extend(gloss_constants());
    constants.extend(grass_constants(cell));

    let shader = shader_module(
      device,
      "grass shader",
      &constants,
      &[
        FRAME_WGSL,
        LIT_WGSL,
        GLOSSY_WGSL,
        include_str!("../grass.wgsl"),
      ],
    );
    let values = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("grass uniform"),
      size: size_of::<GrassValues>() as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("grass group layout"),
      entries: &[wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX,
        ty: wgpu::BindingType::Buffer {
          ty: wgpu::BufferBindingType::Uniform,
          has_dynamic_offset: false,
          min_binding_size: None,
        },
        count: None,
      }],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("grass group"),
      layout: &group_layout,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: values.as_entire_binding(),
      }],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("grass layout"),
      bind_group_layouts: &[Some(&frame.layout), Some(&group_layout)],
      immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
      label: Some("grass pipeline"),
      layout: Some(&layout),
      vertex: wgpu::VertexState {
        module: &shader,
        entry_point: Some("vs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        buffers: &[
          Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<ClumpVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ClumpVertex::ATTRIBUTES,
          }),
          Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<CoverInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &CoverInstance::ATTRIBUTES,
          }),
        ],
      },
      fragment: Some(wgpu::FragmentState {
        module: &shader,
        entry_point: Some("fs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        targets: &[Some(HdrTarget::FORMAT.into())],
      }),
      // A blade is a sheet seen from both sides: no face is left out, and each triangle is
      // sent once (`clump_vertices`).
      primitive: wgpu::PrimitiveState {
        cull_mode: None,
        ..Default::default()
      },
      depth_stencil: Some(DepthBuffer::nearer_wins()),
      multisample: HdrTarget::multisample(),
      multiview_mask: None,
      cache: None,
    });

    Self {
      pipeline,
      bind_group,
      values,
    }
  }
}
