//! A frame that missed its refresh, said as it happens.

use crate::frame_budget::FrameBudget;

/// Says a frame that missed its refresh, with what the frame before it did: the wait for it
/// is what made this one late. `since_last` is the time since the frame before, in seconds,
/// and `waited` how long the display took to hand over the last frame's picture, in
/// milliseconds.
pub(in crate::window) fn say_missed(
  budget: &FrameBudget,
  frames: u32,
  last_work: (f64, u32),
  since_last: Option<f64>,
  waited: f64,
) {
  let Some(seconds) = since_last else {
    return;
  };

  if !budget.missed_refresh(seconds * super::frame::MILLISECONDS_PER_SECOND) {
    return;
  }

  println!(
    "frame {frames} missed its refresh: {:.2} ms against {:.2} ms, {waited:.2} ms of it \
     waiting for the display to hand over the frame; the frame before took {:.2} ms of CPU \
     and uploaded {} chunks",
    seconds * super::frame::MILLISECONDS_PER_SECOND,
    budget.milliseconds(),
    last_work.0,
    last_work.1
  );
}
