//! The day moved on by the time a frame really took.

use rules::day_clock::DayClock;
use rules::frame_step::frame_length;

/// Moves `clock` on by `seconds` of real time, however long that is: the day runs with the
/// clock on the wall, so a frame that took a second moves it a second. One call of
/// `DayClock::advance` moves it by no more than the longest step a frame is taken to last
/// (`rules::frame_step::LONGEST_STEP`), so a longer time is given to it a step at a time.
/// A time that is not a finite number, or is below nothing, moves it nowhere.
///
/// The avatar's own frame stays held to the longest step, as in main.js: after a stall it
/// has moved a tenth of a second while the day has moved the whole pause.
pub fn day_passes(clock: &mut DayClock, seconds: f64) {
  let mut left = if seconds.is_finite() { seconds } else { 0.0 };

  loop {
    let step = frame_length(left);

    if step <= 0.0 {
      return;
    }

    clock.advance(step);
    left -= step;
  }
}
