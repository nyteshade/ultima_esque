//! How each of the weather's pipelines is built.

use crate::scene::{DepthBuffer, HdrTarget};

/// Adds what is drawn to what is there: for light, such as a bolt's or a rainbow's. The
/// browser version's `AdditiveBlending` of a colour already weighed by its opacity.
pub(super) const ADDED: wgpu::BlendState = wgpu::BlendState {
  color: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::One,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
  },
  alpha: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Zero,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
  },
};

/// Lays what is drawn over what is there, for a colour that comes already weighed by how
/// much it hides: cloud, a drop, a puff of smoke.
pub(super) const LAID_OVER: wgpu::BlendState = wgpu::BlendState {
  color: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::One,
    dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
    operation: wgpu::BlendOperation::Add,
  },
  alpha: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Zero,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
  },
};

/// What one pipeline of the weather is made of.
pub(super) struct WeatherDrawn<'parts> {
  /// What it is called in a graphics debugger.
  pub(super) label: &'static str,
  /// Its shader, with `vs_main` and `fs_main`.
  pub(super) shader: &'parts wgpu::ShaderModule,
  /// The layout of its groups.
  pub(super) layout: &'parts wgpu::PipelineLayout,
  /// Its vertex buffers, none for a shape the vertex shader makes from its corner's number.
  pub(super) buffers: &'parts [Option<wgpu::VertexBufferLayout<'parts>>],
  /// How its corners are joined.
  pub(super) topology: wgpu::PrimitiveTopology,
  /// How it is laid on the picture.
  pub(super) blend: wgpu::BlendState,
}

/// A pipeline of the weather: drawn into the picture as light, both faces of every shape
/// (the clouds are seen from below and from above, a streak and a curtain from either
/// side), hidden by whatever nearer was drawn and leaving the depth as it was, as the
/// browser version's `depthWrite: false` materials are.
pub(super) fn weather_pipeline(
  device: &wgpu::Device,
  drawn: &WeatherDrawn<'_>,
) -> wgpu::RenderPipeline {
  device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some(drawn.label),
    layout: Some(drawn.layout),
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
      topology: drawn.topology,
      cull_mode: None,
      ..Default::default()
    },
    depth_stencil: Some(DepthBuffer::seen_through()),
    multisample: HdrTarget::multisample(),
    multiview_mask: None,
    cache: None,
  })
}
