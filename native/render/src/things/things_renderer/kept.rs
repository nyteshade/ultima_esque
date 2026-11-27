//! What culling left of the picture's things, read back for a bench to report.

use super::bucket::{PICTURE, PICTURE_FADING};
use super::things_renderer::ThingsRenderer;
use crate::gpu::{Gpu, read_buffer};
use crate::render_error::RenderError;
use crate::things::occlusion::{INDIRECT_WORDS, OcclusionCull};

/// Bytes in one word of the draws' arguments.
const WORD_BYTES: usize = 4;

impl ThingsRenderer {
  /// How many copies of models, and how many triangles of them, the picture drew in the
  /// last frame drawn once culling had left out what was hidden: read back from the GPU,
  /// which blocks until it has finished. For a bench with no window, between frames.
  ///
  /// # Errors
  ///
  /// Any error of waiting for the GPU or reading the counts back.
  pub(crate) fn kept_after_culling(&self, gpu: &Gpu) -> Result<(u64, u64), RenderError> {
    let draws: Vec<_> = [PICTURE, PICTURE_FADING]
      .into_iter()
      .flat_map(|view| self.draws.get(view).map_or(&[][..], Vec::as_slice))
      .collect();

    if draws.is_empty() {
      return Ok((0, 0));
    }

    let bytes = OcclusionCull::arguments_at(u32::try_from(draws.len()).unwrap_or(u32::MAX), false);
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("kept counts"),
      size: bytes,
      usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let mut encoder = gpu
      .device
      .create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("kept counts"),
      });

    encoder.copy_buffer_to_buffer(&self.occlusion.draws, 0, &staging, 0, bytes);
    gpu.queue.submit([encoder.finish()]);

    let bytes_read = read_buffer(gpu, &staging)?;
    let words: Vec<u32> = bytes_read
      .as_chunks::<WORD_BYTES>()
      .0
      .iter()
      .map(|word| u32::from_le_bytes(*word))
      .collect();
    let (mut copies, mut triangles) = (0_u64, 0_u64);

    for (slot, draw) in draws.iter().enumerate() {
      let at = slot * 2 * INDIRECT_WORDS as usize;
      let kept = u64::from(words.get(at + 1).copied().unwrap_or(0));
      let level_triangles = self
        .level_of(draw.model, draw.level)
        .map_or(0, |level| level.triangles());

      copies += kept;
      triangles += kept * level_triangles;
    }

    Ok((copies, triangles))
  }
}
