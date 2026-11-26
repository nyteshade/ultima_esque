//! A texture painted texel by texel on the CPU, on the GPU with its smaller copies.

use super::mip_chain::mip_chain;
use crate::gpu::Gpu;
use crate::render_error::RenderError;

/// Uploads a square texture `side` texels wide and high, of `format`, whose texels have
/// `channels` bytes each, with every smaller copy of it down to one texel (`mip_chain`),
/// and gives a view of the whole. `texels` holds the rows as they were painted, the first
/// row first: that row is the top of the texture, at 0 down it.
///
/// # Errors
///
/// [`RenderError::TextureBytes`] when `texels` is not `side * side * channels` bytes long.
/// A `format` whose texels are not `channels` bytes is refused by wgpu and reported through
/// the device's error handler.
pub(crate) fn painted_texture(
  gpu: &Gpu,
  label: &str,
  format: wgpu::TextureFormat,
  side: u32,
  channels: usize,
  texels: &[u8],
) -> Result<wgpu::TextureView, RenderError> {
  let levels = mip_chain(side, channels, texels)?;
  // A chain has one level for each halving of a `u32` at most: 33.
  let level_count = u32::try_from(levels.len()).unwrap_or(1);
  let channels = u32::try_from(channels).unwrap_or(u32::MAX);
  let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
    label: Some(label),
    size: wgpu::Extent3d {
      width: side,
      height: side,
      depth_or_array_layers: 1,
    },
    mip_level_count: level_count,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format,
    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    view_formats: &[],
  });

  for (level, bytes) in (0_u32..).zip(&levels) {
    // Each level is half the side of the one before, as `mip_chain` makes them.
    let level_side = side.checked_shr(level).unwrap_or(0).max(1);

    // Bytes that do not fill the level are refused by wgpu and reported, not raised.
    gpu.queue.write_texture(
      wgpu::TexelCopyTextureInfo {
        texture: &texture,
        mip_level: level,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      bytes,
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(level_side.saturating_mul(channels)),
        rows_per_image: Some(level_side),
      },
      wgpu::Extent3d {
        width: level_side,
        height: level_side,
        depth_or_array_layers: 1,
      },
    );
  }

  Ok(texture.create_view(&wgpu::TextureViewDescriptor::default()))
}
