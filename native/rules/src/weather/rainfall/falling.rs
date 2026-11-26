//! What the weather and the camera ask of the drops: which kind, how many, leaning how.

use world::js_number::{cos, max, min, round, sin};

use super::fall_kind::FallKind;
use crate::weather::wind::DOWNWIND;

/// Most drops or flakes in the air at once. Same value as `DROP_COUNT` in rainfall.js.
pub const DROP_COUNT: usize = 2600;

/// [`DROP_COUNT`] as the number the amount is scaled by.
const DROPS_AT_FULL: f64 = 2600.0;

/// Sand in the air above this, 0–1, shows as blown dust where no snow falls. Same value
/// as `DUST_SHOWS_FROM`.
pub const DUST_SHOWS_FROM: f64 = 0.02;

/// A streak's top leans upwind by this many radians under a full wind blowing straight
/// across the view. Same value as `STREAK_LEAN`.
pub const STREAK_LEAN: f64 = 0.35;

/// What is falling and how hard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Falling {
  /// What falls.
  pub kind: FallKind,
  /// How hard, 0–1: the share of [`DROP_COUNT`] in the air.
  pub amount: f64,
}

/// What is falling and how hard, from the weather and the place: `fall` is how hard rain
/// or snow is coming down, 0–1; `dust` how much blown sand is in the air, 0–1; `freezing`
/// whether it is cold enough to snow; `hidden` whether the sky is out of sight, under a
/// roof or under ground. No sand blows where it is freezing.
#[must_use]
pub fn what_falls(fall: f64, dust: f64, freezing: bool, hidden: bool) -> Falling {
  let dusty = if freezing { 0.0 } else { dust };
  let kind = if freezing {
    FallKind::Snow
  } else if dusty > DUST_SHOWS_FROM {
    FallKind::Dust
  } else {
    FallKind::Rain
  };

  Falling {
    kind,
    amount: if hidden { 0.0 } else { max(fall, dusty) },
  }
}

/// How many drops are in the air when it is coming down `amount` hard, 0–1 and clamped to
/// that: 0 to [`DROP_COUNT`], and 0 for an amount that is not a number.
#[must_use]
pub fn drop_count(amount: f64) -> usize {
  let count = round(DROPS_AT_FULL * min(1.0, max(0.0, amount)));

  if count > 0.0 {
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a whole number above 0 and no more than DROP_COUNT, by the clamp above"
    )]
    let whole = count as usize;

    whole
  } else {
    0
  }
}

/// How far a streak leans about the line of sight, in radians, seen by a camera turned
/// `yaw` radians about the upright axis, in a wind blowing `wind` hard, 0–1. Each streak
/// faces the camera and tilts the way it is falling, its top upwind by as much of the
/// wind as blows across the view.
#[must_use]
pub fn streak_lean(yaw: f64, wind: f64) -> f64 {
  let across = DOWNWIND.x * cos(yaw) - DOWNWIND.z * sin(yaw);

  wind * STREAK_LEAN * across
}
