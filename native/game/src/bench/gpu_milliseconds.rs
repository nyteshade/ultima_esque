//! Each part's GPU time for a frame's line in the bench's log.

use render::{FrameTimes, PassTime, TimedPass};

/// Nanoseconds in a millisecond, for a GPU pass time in the frame log.
const NANOSECONDS_PER_MILLISECOND: f64 = 1_000_000.0;

/// Each part's GPU time for a frame's line in the log, in milliseconds, in the order of
/// `TimedPass::ALL`: `None` for a part that did not run or was not recorded, and for every
/// part when the GPU cannot time passes.
pub(super) fn gpu_milliseconds(times: Option<&FrameTimes>) -> Vec<Option<f64>> {
  TimedPass::ALL
    .into_iter()
    .map(|pass| match times.map(|times| times.of(pass)) {
      Some(PassTime::Nanoseconds(nanoseconds)) => Some(nanoseconds / NANOSECONDS_PER_MILLISECOND),
      Some(PassTime::NotRecorded | PassTime::NotRun) | None => None,
    })
    .collect()
}
