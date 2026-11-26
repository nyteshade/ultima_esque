//! Copy a rendered texture to CPU memory.

use crate::gpu::Gpu;
use crate::probe_error::ProbeError;
use crate::read_buffer::read_buffer;

/// Bytes in one pixel of an 8-bit RGBA texture: four channels of one byte each.
const BYTES_PER_PIXEL: u32 = 4;

/// Read an 8-bit RGBA texture back as tightly packed rows: `width * 4` bytes per row, top row
/// first, no padding.
///
/// `texture` needs `TextureUsages::COPY_SRC`. Blocks until the GPU has finished.
///
/// # Errors
/// [`ProbeError::ReadbackFormat`] for any other format, [`ProbeError::TextureTooLarge`], any
/// error of waiting for the GPU, or [`ProbeError::Gpu`] if wgpu rejected the copy.
pub fn read_rgba8(gpu: &Gpu, texture: &wgpu::Texture) -> Result<Vec<u8>, ProbeError> {
  let format = texture.format();
  if !matches!(
    format,
    wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb
  ) {
    return Err(ProbeError::ReadbackFormat(format));
  }

  let size = texture.size();
  let too_large = || ProbeError::TextureTooLarge {
    width: size.width,
    height: size.height,
  };
  let row_bytes = size
    .width
    .checked_mul(BYTES_PER_PIXEL)
    .ok_or_else(too_large)?;
  // wgpu requires each row of a texture-to-buffer copy to start on a 256-byte boundary.
  let padded_row_bytes = row_bytes
    .checked_next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
    .ok_or_else(too_large)?;
  let buffer_bytes = u64::from(padded_row_bytes)
    .checked_mul(u64::from(size.height))
    .ok_or_else(too_large)?;
  let row_length = usize::try_from(row_bytes).map_err(|_| too_large())?;
  let padded_row_length = usize::try_from(padded_row_bytes).map_err(|_| too_large())?;

  let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("texture readback"),
    size: buffer_bytes,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });

  let mut encoder = gpu
    .device
    .create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("texture readback"),
    });
  encoder.copy_texture_to_buffer(
    wgpu::TexelCopyTextureInfo {
      texture,
      mip_level: 0,
      origin: wgpu::Origin3d::ZERO,
      aspect: wgpu::TextureAspect::All,
    },
    wgpu::TexelCopyBufferInfo {
      buffer: &buffer,
      layout: wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(padded_row_bytes),
        rows_per_image: Some(size.height),
      },
    },
    size,
  );
  gpu.queue.submit([encoder.finish()]);

  let padded = read_buffer(&gpu.device, &buffer)?;
  gpu.check_errors()?;

  let mut pixels = Vec::with_capacity(padded.len());
  if padded_row_length > 0 {
    for row in padded.chunks_exact(padded_row_length) {
      pixels.extend(row.iter().take(row_length));
    }
  }

  Ok(pixels)
}
