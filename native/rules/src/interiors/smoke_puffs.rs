//! Chimney smoke. Mirrors `renderer/interiors/smoke-puffs.js`.

use super::furnishing::Point;
use std::f64::consts::PI;
use world::js_number::{max, min, sin};

/// Puffs in the air above each chimney at once. Same value as `PUFFS`.
pub const PUFFS: u32 = 22;

/// How solid a puff looks with the fires below well made up. Same value as `THICK`.
pub const THICK: f64 = 0.12;

/// How long a puff takes to rise and thin out, in seconds. Same value as `LIFE`.
pub const LIFE: f64 = 7.0;

/// How far apart in time neighbouring chimneys send up their puffs, in seconds. Same
/// value as `CHIMNEY_STAGGER`.
const CHIMNEY_STAGGER: f64 = 1.7;

/// The smallest a puff is drawn, in meters across. Same value as `SMALLEST`.
const SMALLEST: f64 = 0.001;

/// How far downwind a puff is carried in its life in still air, and how much farther in
/// a gale, in meters. Same values as in `puffAt`.
const DRIFT_STILL: f64 = 2.0;
/// See [`DRIFT_STILL`].
const DRIFT_GALE: f64 = 15.0;

/// How high a puff rises in its life in still air, and how much less in a gale, in
/// meters. Same values as in `puffAt`.
const RISE_STILL: f64 = 7.5;
/// See [`RISE_STILL`].
const RISE_GALE: f64 = 4.0;

/// How big a puff starts and how much it grows over its life, in meters across; how
/// quickly it swells at first, as the share of its life in which it does so, inverted;
/// and the age from which it thins away, with the share of its life that takes. Same
/// values as in `puffAt`.
const SIZE_START: f64 = 0.35;
/// See [`SIZE_START`].
const SIZE_GROWTH: f64 = 1.9;
/// See [`SIZE_START`].
const SWELL_RATE: f64 = 6.0;
/// See [`SIZE_START`].
const THINS_FROM: f64 = 0.7;
/// See [`SIZE_START`].
const THINS_OVER: f64 = 0.3;

/// How fast a puff sways from side to side, in radians a second, and how far by the end
/// of its life, in meters. Same values as in `puffAt`.
const SWAY_RATE: f64 = 0.7;
/// See [`SWAY_RATE`].
const SWAY: f64 = 0.25;

/// One puff of smoke: its middle and how far across it is, in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Puff {
  /// Where its middle is.
  pub at: Point,
  /// How far across it is, in meters.
  pub size: f64,
}

/// How solid the smoke looks, 0–1, from how well the fires below are burning, 0–1:
/// banked for the night, fires give only a wisp.
pub fn smoke_opacity(fires: f64) -> f64 {
  THICK * fires
}

/// Says where puff `puff` (from 0 to [`PUFFS`] less one) of the place's chimney `c`
/// (from 0) is at `seconds`, and how big it has grown. `chimney` is the top of the
/// chimney, `wind` how hard the wind is blowing, 0–1, and `downwind` the way it blows,
/// as a unit vector `(x, z)` on the ground.
///
/// Puffs leave each chimney in turn, rise, lean over as far as the wind is blowing,
/// swell and thin away.
pub fn puff_at(
  chimney: Point,
  c: f64,
  puff: f64,
  seconds: f64,
  wind: f64,
  downwind: (f64, f64),
) -> Puff {
  let drift = DRIFT_STILL + DRIFT_GALE * wind;
  let rise = RISE_STILL - RISE_GALE * wind;
  let age = ((seconds + c * CHIMNEY_STAGGER) / LIFE + puff / f64::from(PUFFS)) % 1.0;
  let size = (SIZE_START + age * SIZE_GROWTH)
    * sin(min(1.0, age * SWELL_RATE) * PI / 2.0)
    * (1.0 - max(0.0, age - THINS_FROM) / THINS_OVER);

  Puff {
    at: Point::new(
      chimney.x + age * age * drift * downwind.0 + sin(seconds * SWAY_RATE + puff + c) * SWAY * age,
      chimney.y + age * rise,
      chimney.z + age * age * drift * downwind.1,
    ),
    size: max(SMALLEST, size),
  }
}
