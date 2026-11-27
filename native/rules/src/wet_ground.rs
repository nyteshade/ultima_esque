//! Wet ground: how wet the ground is as rain comes on and stops, and what soaking does to
//! its colour and its sheen. Mirrors `renderer/terrain/wet-ground.js`.

use world::js_number::exp;

use crate::frame_step::frame_length;

/// How much of its colour soaked ground loses: wet earth and stone are darker. Same value
/// as `WET_DARKER` in wet-ground.js.
pub const WET_DARKER: f64 = 0.28;

/// How much smoother to light soaking rain makes the ground, as the roughness it takes off.
/// Same value as `WET_SMOOTHER`.
pub const WET_SMOOTHER: f64 = 0.55;

/// How long the ground takes to soak through or dry out, in seconds: what is left of the
/// gap between how wet it is and how wet the rain would leave it falls by e (to 37 in 100)
/// in this long. It is the pace the ground took when it closed 1 in 100 of the gap each
/// frame, at the 60 frames a second the browser version was tuned at:
/// 1 / (60 × −ln 0.99) = 1.658 s. Same value as `SOAK_SECONDS`.
pub const SOAK_SECONDS: f64 = 1.658;

/// How wet the ground is after a frame, 0 dry to 1 soaked: `wetness` is how wet it was (0
/// to begin with), `rain` how hard rain falls on it, 0–1 (none where what falls is snow),
/// and `dt` the frame's length in seconds, as [`frame_length`] takes it. It eases toward
/// `rain`, as much in one long frame as in the many short ones of the same time. Goes
/// through `Math.exp`. Mirrors `wetnessAfter`.
#[must_use]
pub fn wetness_after(wetness: f64, rain: f64, dt: f64) -> f64 {
  wetness + (rain - wetness) * (1.0 - exp(-frame_length(dt) / SOAK_SECONDS))
}
