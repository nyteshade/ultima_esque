//! Bring the GPU up to speed before the first frame that counts.

use super::submit_frame::{Handing, submit_frame};
use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::scene::Scene;

/// How many times the first view is drawn, and waited for, after its first drawing and
/// before the first frame that is timed or shown.
///
/// The first view's ground is built on the CPU while the GPU stands idle, and is then handed
/// to it all at once: a hundred and fifty megabytes of buffers it has never touched, and
/// every pipeline for the first time. Measured on an M3 Max over the flight's first view
/// (3456x2234, 225 chunks): that first drawing takes 47 to 66 ms, the one after it 11 to
/// 19 ms, the next 5 to 8 ms, and from the fourth on a frame takes what it takes for the
/// rest of the run (about 4.5 ms). The GPU begins the slow ones late, 6 to 8 ms after it is
/// handed them: it is coming up from idle, and an idle of 150 ms put in after the first
/// drawing makes the following six frames slow again (6 to 14 ms) with nothing new to
/// touch. It is not the chunks' staging copies (uploaded straight into mapped buffers, the
/// second drawing was as late), nor the pass timer (untimed drawings are as late).
///
/// Three more drawings therefore bring the GPU to speed, so that the first frame a bench
/// times or a player sees move is an ordinary one.
pub(super) const WARM_UP_DRAWS: u32 = 3;

/// Draws `scene`, as last prepared, into `target` [`WARM_UP_DRAWS`] times, waiting for the
/// GPU after each. Nothing is timed and nothing is shown.
pub(super) fn warm_up(
  gpu: &Gpu,
  scene: &Scene,
  target: &wgpu::TextureView,
) -> Result<(), RenderError> {
  for _ in 0..WARM_UP_DRAWS {
    submit_frame(gpu, scene, target, None, Handing::Whole);
    gpu.wait()?;
  }

  gpu.check_errors()
}
