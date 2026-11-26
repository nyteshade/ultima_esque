//! How long a frame is taken to have lasted. Everything that moves by the frame's time
//! takes its length from here, whether it is told the length (the weather, the leaves,
//! the herds) or the time now and the time before (a chunk's sails and people at their
//! work), so a length that is not a finite number, one that runs backwards and one that
//! is very long are each decided once. Mirrors `renderer/frame-step.js`.

/// The longest a frame is taken to have lasted, in seconds. A chunk that was out of sight
/// was not told the time, and must not leap ahead by all it missed when it is seen again;
/// and a program left in the background must not come back a minute older in one step.
/// Ten frames a second is the slowest the game is taken to run at: below that it slows
/// down instead of taking longer steps. Same value as `LONGEST_STEP` in frame-step.js.
pub const LONGEST_STEP: f64 = 0.1;

/// Says how long a frame is taken to have lasted, in seconds, from the length it was
/// measured at, in seconds. Every rule that is told a frame's length passes it through
/// here first: 0 for a length that is not a finite number (a clock that gave no answer
/// must not stick in what is added up from it) and for one below 0 (a clock that ran
/// backwards), and never more than [`LONGEST_STEP`].
///
/// ```
/// use rules::frame_step::{LONGEST_STEP, frame_length};
///
/// assert_eq!(frame_length(1.0 / 60.0), 1.0 / 60.0);
/// assert_eq!(frame_length(f64::NAN), 0.0);
/// assert_eq!(frame_length(-0.016), 0.0);
/// assert_eq!(frame_length(30.0), LONGEST_STEP);
/// ```
pub fn frame_length(length: f64) -> f64 {
  if !length.is_finite() || length <= 0.0 {
    return 0.0;
  }

  // Both are finite here, so `f64::min` is JavaScript's `Math.min`.
  length.min(LONGEST_STEP)
}

/// Says how long the frame lasted, in seconds, from the frame's time and the time of the
/// frame before, both in seconds, as [`frame_length`] takes the difference.
pub fn frame_step(seconds: f64, last: f64) -> f64 {
  frame_length(seconds - last)
}
