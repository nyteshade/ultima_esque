//! The two pipelines living things are drawn with, and the layout of what they read.

use models::Dye;

use super::life_gpu_vertex::{LifeGpuVertex, TAG_BITS, WEIGHT_ONE};
use crate::gpu::Gpu;
use crate::scene::{
  DepthBuffer, FRAME_WGSL, FrameUniform, GLOSSY_WGSL, HdrTarget, LIT_WGSL, gloss_constants,
};
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::{CASTER_WGSL, ShadowMaps};

/// What both shaders read of each drawn thing, put ahead of each.
const SHARED_WGSL: &str = include_str!("life_shared.wgsl");

/// The pipelines and the layout of their second group.
pub(super) struct LifePipelines {
  /// Draws living things into the picture.
  pub(super) picture: wgpu::RenderPipeline,
  /// Draws them into a shadow map.
  pub(super) shadow: wgpu::RenderPipeline,
  /// Group 1: the bones and the instances.
  pub(super) layout: wgpu::BindGroupLayout,
}

/// The figures the shaders take from Rust: how the tags are packed and which dye slot's
/// glow counts.
fn constants() -> Vec<WgslConstant> {
  vec![
    WgslConstant::U32("TAG_BITS", TAG_BITS),
    WgslConstant::U32("TAG_MASK", (1 << TAG_BITS) - 1),
    WgslConstant::F32("WEIGHT_ONE", WEIGHT_ONE),
    // The accent is the last of the six slots, numbered from 1 on a vertex.
    WgslConstant::U32("ACCENT_SLOT", u32::from(Dye::Accent.number()) - 1),
  ]
}

/// One storage buffer of the second group, read by the vertex shaders.
fn storage(binding: u32) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    visibility: wgpu::ShaderStages::VERTEX,
    ty: wgpu::BindingType::Buffer {
      ty: wgpu::BufferBindingType::Storage { read_only: true },
      has_dynamic_offset: false,
      min_binding_size: None,
    },
    count: None,
  }
}

impl LifePipelines {
  /// Builds both pipelines.
  pub(super) fn new(gpu: &Gpu, frame: &FrameUniform, shadows: &ShadowMaps) -> Self {
    let device = &gpu.device;
    let mut picture_constants = ShadowMaps::wgsl_constants();

    picture_constants.extend(gloss_constants());
    picture_constants.extend(constants());

    let shader = shader_module(
      device,
      "living things' shader",
      &picture_constants,
      &[
        FRAME_WGSL,
        LIT_WGSL,
        GLOSSY_WGSL,
        SHARED_WGSL,
        include_str!("life.wgsl"),
      ],
    );
    let shadow_shader = shader_module(
      device,
      "living things' shadow shader",
      &constants(),
      &[CASTER_WGSL, SHARED_WGSL, include_str!("life_shadow.wgsl")],
    );
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("living things' bones and instances"),
      entries: &[storage(0), storage(1)],
    });
    let buffers = [Some(wgpu::VertexBufferLayout {
      array_stride: size_of::<LifeGpuVertex>() as wgpu::BufferAddress,
      step_mode: wgpu::VertexStepMode::Vertex,
      attributes: &LifeGpuVertex::ATTRIBUTES,
    })];
    let picture_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("living things' layout"),
      bind_group_layouts: &[Some(&frame.layout), Some(&layout)],
      immediate_size: 0,
    });
    let picture = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
      label: Some("living things' pipeline"),
      layout: Some(&picture_layout),
      vertex: wgpu::VertexState {
        module: &shader,
        entry_point: Some("vs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        buffers: &buffers,
      },
      fragment: Some(wgpu::FragmentState {
        module: &shader,
        entry_point: Some("fs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        targets: &[Some(HdrTarget::FORMAT.into())],
      }),
      // Every part is a closed surface wound counter-clockwise seen from outside.
      primitive: wgpu::PrimitiveState {
        front_face: wgpu::FrontFace::Ccw,
        cull_mode: Some(wgpu::Face::Back),
        ..Default::default()
      },
      depth_stencil: Some(DepthBuffer::nearer_wins()),
      multisample: HdrTarget::multisample(),
      multiview_mask: None,
      cache: None,
    });
    let shadow_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("living things' shadow layout"),
      bind_group_layouts: &[Some(&shadows.caster_layout), Some(&layout)],
      immediate_size: 0,
    });
    let shadow = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
      label: Some("living things' shadow pipeline"),
      layout: Some(&shadow_layout),
      vertex: wgpu::VertexState {
        module: &shadow_shader,
        entry_point: Some("vs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        buffers: &buffers,
      },
      fragment: None,
      primitive: ShadowMaps::caster_faces(),
      depth_stencil: Some(ShadowMaps::caster_depth()),
      multisample: wgpu::MultisampleState::default(),
      multiview_mask: None,
      cache: None,
    });

    Self {
      picture,
      shadow,
      layout,
    }
  }
}
