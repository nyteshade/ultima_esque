//! The height of the tide at an hour of the day. Mirrors `renderer/tide-height.js`.

use std::f64::consts::PI;
use world::js_number::cos;

/// How far the tide rises above and falls below mean sea level, in meters. Same value as
/// `TIDE_REACH` in tide-height.js.
pub const TIDE_REACH: f64 = 0.14;

/// The hour of the first high water: half past one. Same value as the `1.5` in `tideAt`.
const HIGH_WATER_HOUR: f64 = 1.5;

/// Hours in a day. Same value as the `24` in `tideAt`.
const HOURS_IN_A_DAY: f64 = 24.0;

/// A day turns the tide through this many times pi, in radians: two whole tides. Same
/// value as the `Math.PI * 4` in `tideAt`.
const PIS_IN_A_DAY: f64 = 4.0;

/// Gives how far the sea stands above mean sea level, in meters, at an hour of the day,
/// 0–24: two high waters and two low in each day, with high water at half past one,
/// morning and afternoon.
pub fn tide_at(hour: f64) -> f64 {
  TIDE_REACH * cos((hour - HIGH_WATER_HOUR) / HOURS_IN_A_DAY * PI * PIS_IN_A_DAY)
}
