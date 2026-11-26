//! Someone a plan puts in a place.

use super::palette::Palette;

/// Someone who lives or works in a place: where they stand and how they keep their day.
/// Mirrors the `person` of an `Item` in `renderer/interiors/furniture/common.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Person {
  /// Where they stand or sit, along x, in meters.
  pub x: f64,
  /// Where they stand or sit, along z, in meters.
  pub z: f64,
  /// Which way they face when left alone, in radians. 0 faces the door.
  pub turn: f64,
  /// What they look like and wear.
  pub palette: Palette,
  /// Height of the seat they sit on, in meters; `None` for someone standing.
  pub seat: Option<f64>,
  /// Middle of the bed they sleep in, as `(x, z)` in meters, its head toward -z.
  pub bed: Option<(f64, f64)>,
  /// The hours of the day between which they are here at all, as `(from, to)`.
  pub hours: Option<(f64, f64)>,
  /// Their post, which decides what they talk about: `guard`, `innkeeper`, `keeper`,
  /// `lord` or `trader`.
  pub trade: Option<&'static str>,
}
