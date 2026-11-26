//! Copy a GPU buffer's contents to CPU memory.

use std::sync::mpsc;

use super::gpu::Gpu;
use crate::render_error::RenderError;

/// Wait for all submitted work, then return every byte of `buffer`.
///
/// `buffer` needs `BufferUsages::MAP_READ` and must not already be mapped; a buffer that is
/// either is refused by wgpu and comes back as [`RenderError::BufferMap`]. This blocks, which
/// suits a screenshot; a frame loop maps in one frame and reads in a later one (`PassTimer`).
pub(crate) fn read_buffer(gpu: &Gpu, buffer: &wgpu::Buffer) -> Result<Vec<u8>, RenderError> {
  let (sender, receiver) = mpsc::channel();
  buffer.map_async(wgpu::MapMode::Read, .., move |mapped| {
    // The receiver is gone only if the wait below already failed, so there is no one to tell.
    let _ = sender.send(mapped);
  });

  // The map callback runs inside this wait, on this thread.
  gpu.wait()?;
  receiver
    .try_recv()
    .map_err(|_| RenderError::BufferMapNotReported)?
    .map_err(RenderError::BufferMap)?;

  let bytes = buffer
    .get_mapped_range(..)
    .map_err(RenderError::MappedRange)?
    .to_vec();
  // The borrowed view above is already dropped; `unmap` panics while one is alive.
  buffer.unmap();

  Ok(bytes)
}
