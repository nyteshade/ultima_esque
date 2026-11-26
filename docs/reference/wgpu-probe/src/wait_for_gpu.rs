//! Block until the GPU has finished everything submitted so far.

use std::time::Duration;

use crate::probe_error::ProbeError;

/// Longest the probe waits for the GPU to finish submitted work, in seconds. The probe's work
/// takes well under a millisecond, so reaching this means the GPU is stuck; failing then is
/// better than hanging a command-line tool.
const GPU_WAIT_SECONDS: u64 = 5;

/// Wait until every submission made so far has finished on the GPU. Buffer-map callbacks that
/// became ready run inside this call, on this thread.
///
/// This blocks, which suits a one-shot tool. A frame loop does not wait: it polls with
/// `PollType::Poll` once a frame and picks results up when they arrive.
///
/// # Errors
/// [`ProbeError::GpuWait`] when the wait limit passes.
pub(crate) fn wait_for_gpu(device: &wgpu::Device) -> Result<(), ProbeError> {
  device
    .poll(wgpu::PollType::Wait {
      submission_index: None,
      timeout: Some(Duration::from_secs(GPU_WAIT_SECONDS)),
    })
    .map(|_status| ())
    .map_err(ProbeError::GpuWait)
}
