//! The six pipelines things on the land are drawn with.

use crate::scene::{
  DepthBuffer, FRAME_WGSL, FrameUniform, GLOSSY_WGSL, HdrTarget, LIT_WGSL, gloss_constants,
};
use crate::shader_source::shader_module;
use crate::shadow::{CASTER_WGSL, ShadowMaps};
use crate::things::grain_group::GrainGroup;
use crate::things::thing_instance::ThingInstance;
use crate::things::thing_vertex::ThingVertex;
use crate::things::things_constants::{surface_constants, wind_constants};
use crate::weather::wet_constants;

/// The WGSL both shaders share: how a copy is placed and how the wind moves it.
const SHARED_WGSL: &str = include_str!("../things_shared.wgsl");

/// The two vertex buffers every pipeline here reads: a model's vertices, and one
/// [`ThingInstance`] per copy.
fn vertex_buffers() -> [Option<wgpu::VertexBufferLayout<'static>>; 2] {
  [
    Some(wgpu::VertexBufferLayout {
      array_stride: size_of::<ThingVertex>() as wgpu::BufferAddress,
      step_mode: wgpu::VertexStepMode::Vertex,
      attributes: &ThingVertex::ATTRIBUTES,
    }),
    Some(wgpu::VertexBufferLayout {
      array_stride: size_of::<ThingInstance>() as wgpu::BufferAddress,
      step_mode: wgpu::VertexStepMode::Instance,
      attributes: &ThingInstance::ATTRIBUTES,
    }),
  ]
}

/// The pipelines things are drawn with.
pub(super) struct ThingPipelines {
  /// Into the picture, what is closed: back faces left out.
  pub(super) solid: wgpu::RenderPipeline,
  /// Into the picture, what is thin: both faces drawn.
  pub(super) sheets: wgpu::RenderPipeline,
  /// Into the picture, what is closed, of a thing only some of whose pixels show.
  pub(super) fading_solid: wgpu::RenderPipeline,
  /// Into the picture, what is thin, of such a thing.
  pub(super) fading_sheets: wgpu::RenderPipeline,
  /// Into a shadow map, what is closed: only the faces turned from the sun.
  pub(super) shadow_solid: wgpu::RenderPipeline,
  /// Into a shadow map, what is thin: both faces.
  pub(super) shadow_sheets: wgpu::RenderPipeline,
}

impl ThingPipelines {
  /// Builds the four pipelines.
  pub(super) fn new(
    device: &wgpu::Device,
    frame: &FrameUniform,
    shadows: &ShadowMaps,
    grain: &GrainGroup,
  ) -> Self {
    let mut constants = ShadowMaps::wgsl_constants();

    constants.extend(gloss_constants());
    constants.extend(wind_constants());
    constants.extend(surface_constants());
    constants.extend(wet_constants());

    let shader = shader_module(
      device,
      "things shader",
      &constants,
      &[
        FRAME_WGSL,
        LIT_WGSL,
        GLOSSY_WGSL,
        SHARED_WGSL,
        include_str!("../things_grain.wgsl"),
        include_str!("../things.wgsl"),
      ],
    );
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("things layout"),
      bind_group_layouts: &[Some(&frame.layout), Some(&grain.layout)],
      immediate_size: 0,
    });
    let picture = |label, cull_mode, fragment| {
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
          module: &shader,
          entry_point: Some("vs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &vertex_buffers(),
        },
        fragment: Some(wgpu::FragmentState {
          module: &shader,
          entry_point: Some(fragment),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[Some(HdrTarget::FORMAT.into())],
        }),
        // Every model winds its triangles counter-clockwise seen from outside.
        primitive: wgpu::PrimitiveState {
          front_face: wgpu::FrontFace::Ccw,
          cull_mode,
          ..Default::default()
        },
        depth_stencil: Some(DepthBuffer::nearer_wins()),
        multisample: HdrTarget::multisample(),
        multiview_mask: None,
        cache: None,
      })
    };
    let shadow_shader = shader_module(
      device,
      "things shadow shader",
      &wind_constants(),
      &[
        CASTER_WGSL,
        SHARED_WGSL,
        include_str!("../things_shadow.wgsl"),
      ],
    );
    let shadow_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("things shadow layout"),
      bind_group_layouts: &[Some(&shadows.caster_layout)],
      immediate_size: 0,
    });
    let shadow = |label, primitive| {
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&shadow_layout),
        vertex: wgpu::VertexState {
          module: &shadow_shader,
          entry_point: Some("vs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &vertex_buffers(),
        },
        fragment: None,
        primitive,
        depth_stencil: Some(ShadowMaps::caster_depth()),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
      })
    };

    Self {
      solid: picture("things pipeline", Some(wgpu::Face::Back), "fs_whole"),
      sheets: picture("thin things pipeline", None, "fs_whole"),
      fading_solid: picture(
        "fading things pipeline",
        Some(wgpu::Face::Back),
        "fs_fading",
      ),
      fading_sheets: picture("fading thin things pipeline", None, "fs_fading"),
      shadow_solid: shadow("things shadow pipeline", ShadowMaps::caster_faces()),
      // A sheet has no inside to keep out of the map: both its faces are drawn.
      shadow_sheets: shadow(
        "thin things shadow pipeline",
        wgpu::PrimitiveState {
          cull_mode: None,
          ..ShadowMaps::caster_faces()
        },
      ),
    }
  }
}
