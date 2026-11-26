//! Block until the GPU has finished everything submitted so far.

use std::time::Duration;

use crate::render_error::RenderError;

/// Longest a blocking wait for the GPU lasts, in seconds. A frame takes milliseconds and the
/// largest single job, building every chunk in view at once, well under a second, so reaching
/// this means the GPU is stuck; failing then is better than hanging a command-line run.
const GPU_WAIT_SECONDS: u64 = 5;

/// Wait until every submission made so far has finished on the GPU. Callbacks that became
/// ready (buffer maps, work-done notices) run inside this call, on this thread.
pub(super) fn wait_for_gpu(device: &wgpu::Device) -> Result<(), RenderError> {
  device
    .poll(wgpu::PollType::Wait {
      submission_index: None,
      timeout: Some(Duration::from_secs(GPU_WAIT_SECONDS)),
    })
    .map(|_status| ())
    .map_err(RenderError::GpuWait)
}
