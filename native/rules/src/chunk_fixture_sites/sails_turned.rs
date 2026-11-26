//! How a mill's sails turn. Mirrors `sailsTurned` in `renderer/chunk-fixture-sites.js`.

/// How far round the sails may already be when a mill is first seen, in radians: a draw
/// from 0 up to 1 times this. Same value as `SAILS_START_SPREAD` in
/// chunk-fixture-sites.js.
pub const SAILS_START_SPREAD: f64 = 6.0;

/// How fast sails turn in still air, in radians a second. Same value as `SAILS_STILL` in
/// chunk-fixture-sites.js.
const SAILS_STILL: f64 = 0.1;

/// How much faster they turn in a gale, in radians a second. Same value as `SAILS_GALE`
/// in chunk-fixture-sites.js.
const SAILS_GALE: f64 = 1.1;

use crate::frame_step::frame_length;

/// Turns a mill's sails by one frame and says how far round they are now, in radians.
/// `spun` is how far round they were, `step` how long the frame lasted, in seconds, taken
/// as `frame_length` has it, and `wind` how hard the wind is blowing, 0–1. Sails turn as fast as the
/// wind drives them: barely in still air, briskly in a gale.
pub fn sails_turned(spun: f64, step: f64, wind: f64) -> f64 {
  spun + frame_length(step) * (SAILS_STILL + SAILS_GALE * wind)
}
