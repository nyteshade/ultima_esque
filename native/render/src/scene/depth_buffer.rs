//! The depth buffer, which keeps near ground in front of far ground.

use super::hdr_target::HdrTarget;

/// A depth texture the size of the picture, with as many samples a pixel as the picture is
/// drawn with.
///
/// Depth is reversed: 1 at the camera's near limit, falling to 0 at infinity. Stored as a
/// 32-bit float, that keeps distant ground apart as well as near ground.
pub(crate) struct DepthBuffer {
  /// What a pass attaches, and what the soft-shadow pass reads.
  pub(crate) view: wgpu::TextureView,
}

impl DepthBuffer {
  /// The depth format every pipeline of the picture is built for.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

  /// The depth each frame starts from: infinitely far, which reversed depth stores as 0.
  pub(crate) const FARTHEST: f32 = 0.0;

  /// What a pipeline whose surfaces hide one another puts in `depth_stencil`: nearer wins,
  /// which with reversed depth is the greater value.
  pub(crate) fn nearer_wins() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
      format: Self::FORMAT,
      depth_write_enabled: Some(true),
      depth_compare: Some(wgpu::CompareFunction::Greater),
      stencil: wgpu::StencilState::default(),
      bias: wgpu::DepthBiasState::default(),
    }
  }

  /// What a pipeline of the sky puts in `depth_stencil`: it is drawn at the farthest depth
  /// and shows only where nothing nearer was drawn, and it leaves the depth as it was.
  pub(crate) fn behind_everything() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
      depth_write_enabled: Some(false),
      depth_compare: Some(wgpu::CompareFunction::Equal),
      ..Self::nearer_wins()
    }
  }

  /// What a pipeline of something see-through puts in `depth_stencil`: it is hidden by what
  /// is nearer, but leaves the depth as it was, so that what lies behind it is still the
  /// surface there. The soft-shadow pass then reads the seabed through the water, as the
  /// browser version does (`depthWrite: false`).
  pub(crate) fn seen_through() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
      depth_write_enabled: Some(false),
      ..Self::nearer_wins()
    }
  }

  /// A depth buffer for a picture of this size, in pixels. A size of zero or beyond the GPU's
  /// limit is refused by wgpu and reported through the device's error handler.
  pub(crate) fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("depth buffer"),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: HdrTarget::SAMPLES,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
    });

    Self {
      view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
    }
  }
}
