//! Copy a GPU buffer's contents to CPU memory.

use std::sync::mpsc;

use crate::probe_error::ProbeError;
use crate::wait_for_gpu::wait_for_gpu;

/// Wait for all submitted work, then return every byte of `buffer`.
///
/// `buffer` needs `BufferUsages::MAP_READ` and must not already be mapped. This blocks, which
/// suits a one-shot tool; a frame loop maps a buffer in one frame and reads it in a later one.
///
/// # Errors
/// [`ProbeError::GpuWait`] when the wait limit passes, or one of the buffer-map errors.
pub(crate) fn read_buffer(
  device: &wgpu::Device,
  buffer: &wgpu::Buffer,
) -> Result<Vec<u8>, ProbeError> {
  let (sender, receiver) = mpsc::channel();
  buffer.map_async(wgpu::MapMode::Read, .., move |mapped| {
    // The receiver is gone only if the wait below already failed, so there is no one to tell.
    let _ = sender.send(mapped);
  });

  // The map callback runs inside this wait, on this thread.
  wait_for_gpu(device)?;
  receiver
    .try_recv()
    .map_err(|_| ProbeError::BufferMapNotReported)?
    .map_err(ProbeError::BufferMap)?;

  let bytes = buffer
    .get_mapped_range(..)
    .map_err(ProbeError::MappedRange)?
    .to_vec();
  // The borrowed view above is already dropped; `unmap` panics while one is alive.
  buffer.unmap();

  Ok(bytes)
}
