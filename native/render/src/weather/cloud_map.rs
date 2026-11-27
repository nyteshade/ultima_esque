//! The cloud map on the GPU: one texture that the cloud layer and every cloud's shadow read,
//! so each shadow lies under the cloud that casts it.

use rules::textures::painted;
use rules::weather::{CLOUD_TEXELS, cloud_pixel};

use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::water::painted_texture;

/// A texel of the map: mottling in red, green and blue, thickness in the fourth byte.
const CLOUD_CHANNELS: usize = 4;

/// How far a lookup may stretch along the view when the layer is seen at a glance, in
/// texels across for each along. Same value as `ANISOTROPY` of the sea's textures
/// (`water/sea_group.rs`, after `anisotropy = 8` in noise-textures.js): the layer far off
/// is seen as edge-on as the sea is.
const ANISOTROPY: u16 = 8;

/// The painted cloud map with its smaller copies, and the repeating sampler it is read
/// through. Group 0 carries both (`crate::scene::FrameUniform`), since every lit surface
/// reads the shadows from it.
pub(crate) struct CloudMap {
  /// The whole map, every smaller copy included.
  pub(crate) view: wgpu::TextureView,
  /// Repeats both ways, blends between texels and between copies.
  pub(crate) sampler: wgpu::Sampler,
}

impl CloudMap {
  /// Paints the map texel by texel as `rules::weather::cloud_pixel` says, as the browser
  /// version's `createCloudTexture` does, and uploads it.
  ///
  /// # Errors
  ///
  /// [`RenderError::TextureBytes`] if the painting is not the size of the texture.
  pub(crate) fn new(gpu: &Gpu) -> Result<Self, RenderError> {
    let view = painted_texture(
      gpu,
      "cloud map",
      wgpu::TextureFormat::Rgba8Unorm,
      CLOUD_TEXELS,
      CLOUD_CHANNELS,
      &painted(CLOUD_TEXELS, cloud_pixel),
    )?;
    let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("cloud map sampler"),
      address_mode_u: wgpu::AddressMode::Repeat,
      address_mode_v: wgpu::AddressMode::Repeat,
      address_mode_w: wgpu::AddressMode::Repeat,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      mipmap_filter: wgpu::MipmapFilterMode::Linear,
      anisotropy_clamp: ANISOTROPY,
      ..Default::default()
    });

    Ok(Self { view, sampler })
  }
}
