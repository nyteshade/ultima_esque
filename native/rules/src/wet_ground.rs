//! Wet ground: how wet the ground is as rain comes on and stops, and what soaking does to
//! its colour and its sheen. Mirrors `renderer/terrain/wet-ground.js`.

use world::js_number::exp;

use crate::day_clock::HOUR_SECONDS;
use crate::frame_step::frame_length;

/// How much of its colour soaked ground loses: wet earth and stone are darker. Same value
/// as `WET_DARKER` in wet-ground.js.
pub const WET_DARKER: f64 = 0.28;

/// How much smoother to light soaking rain makes the ground, as the roughness it takes off.
/// Same value as `WET_SMOOTHER`.
pub const WET_SMOOTHER: f64 = 0.55;

/// How long the ground takes to soak through as rain comes on, in seconds: what is left of
/// the gap between how wet it is and how wet the rain would leave it falls by e (to 37 in
/// 100) in this long. It is the pace the ground took when it closed 1 in 100 of the gap
/// each frame, at the 60 frames a second the browser version was tuned at:
/// 1 / (60 × −ln 0.99) = 1.658 s, which by the world's clock (an hour a minute) is under
/// two minutes of steady rain: about how long rain takes to darken dry earth and stone.
/// Same value as `SOAK_SECONDS`.
pub const SOAK_SECONDS: f64 = 1.658;

/// How many hours of the world's clock wet ground takes to dry by e (to 37 in 100 of its
/// wetness) once the rain has stopped or eased: wet paving and topsoil lose most of their
/// surface water in a few hours of mild weather, so after three hours (three minutes of
/// play) one twentieth of the wetness is left. Same value as `DRYING_HOURS`.
pub const DRYING_HOURS: f64 = 1.0;

/// How long the ground takes to dry by e once the rain eases, in seconds: [`DRYING_HOURS`]
/// of the world's clock. Same value as `DRY_SECONDS`.
pub const DRY_SECONDS: f64 = DRYING_HOURS * HOUR_SECONDS;

/// How wet the ground is after a frame, 0 dry to 1 soaked: `wetness` is how wet it was (0
/// to begin with), `rain` how hard rain falls on it, 0–1 (none where what falls is snow),
/// and `dt` the frame's length in seconds, as [`frame_length`] takes it. It eases toward
/// `rain`, soaking in [`SOAK_SECONDS`] while the rain is heavier than the ground is wet and
/// drying in [`DRY_SECONDS`] otherwise, as much in one long frame as in the many short ones
/// of the same time. Goes through `Math.exp`. Mirrors `wetnessAfter`.
#[must_use]
pub fn wetness_after(wetness: f64, rain: f64, dt: f64) -> f64 {
  let seconds = if rain > wetness {
    SOAK_SECONDS
  } else {
    DRY_SECONDS
  };

  wetness + (rain - wetness) * (1.0 - exp(-frame_length(dt) / seconds))
}
