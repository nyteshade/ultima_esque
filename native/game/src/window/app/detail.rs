//! The detail for the next frame, from this frame's work.

use crate::detail_governor::DetailGovernor;
use crate::frame_budget::FrameBudget;
use crate::window::window_session::WindowSession;

/// The share of its time a frame is taken to fill when nothing measures it and it did not
/// miss its refresh: between the governor's two lines, so the detail neither rises on no
/// evidence nor falls.
const UNMEASURED_LOAD: f64 =
  (crate::DetailGovernor::FULL_FROM + crate::DetailGovernor::ROOM_UNDER) / 2.0;

/// Steers how far off levels of detail are kept by how long this frame took: the longer of
/// the CPU's and the GPU's as last measured (its times arrive a few frames late). The two
/// work at once, the CPU on the next frame while the GPU draws this one, so a frame takes
/// the longer of them, not both added: added, a frame of 15 ms on the GPU and 3 on the CPU
/// that held its refresh counted as over, and the detail fell for no reason. Where the GPU
/// cannot time passes, only a missed refresh says a frame was over.
pub(in crate::window) fn choose_detail(
  governor: Option<&mut DetailGovernor>,
  last_gpu: Option<f64>,
  last_work: f64,
  since_last: Option<f64>,
  budget: &FrameBudget,
  session: &mut WindowSession,
) {
  if let (Some(governor), Some(seconds)) = (governor, since_last) {
    let work = match last_gpu {
      Some(gpu) => gpu.max(last_work),
      None if budget.missed_refresh(seconds * super::frame::MILLISECONDS_PER_SECOND) => {
        seconds * super::frame::MILLISECONDS_PER_SECOND
      }
      None => budget.milliseconds() * UNMEASURED_LOAD,
    };

    session
      .scene
      .set_detail(governor.frame(work, budget, seconds));
  }
}
