//! One ring on the water as it shows now.

use world::js_number::pow;

/// A ring starts at this share of its full size and grows by the rest. Same values as
/// `0.15 + 0.85 * Math.sqrt(spread)` in `ringRadius`.
const STARTING_SHARE: f64 = 0.15;
/// See [`STARTING_SHARE`].
const GROWING_SHARE: f64 = 0.85;

/// A size is how far across a ring grows; its radius is the size over this. Same value as
/// the `/ 2` in `ringRadius`.
const ACROSS_PER_RADIUS: f64 = 2.0;

/// How bright a ring is as it starts: what it adds to each colour of the picture. Same
/// value as the `0.3` in `ringGlow`.
const STARTING_GLOW: f64 = 0.3;

/// The glow falls with the life left raised to this power, so a ring fades fastest at
/// first. Same value as the `1.5` in `ringGlow`.
const FADING_POWER: f64 = 1.5;

/// One ring as it shows after a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownRing {
  /// Middle of the ring, in meters east.
  pub x: f64,
  /// Middle of the ring, in meters south.
  pub z: f64,
  /// Its outer radius now, in meters.
  pub radius: f64,
  /// How bright it is now: what it adds to each colour of the picture, 0 once it has
  /// faded.
  pub glow: f64,
}

/// How wide a ring has grown: its outer radius, in meters, for a ring that will be `size`
/// meters across when it has spread out and has had `spread` of its life, 0–1.
#[must_use]
pub fn ring_radius(size: f64, spread: f64) -> f64 {
  size * (STARTING_SHARE + GROWING_SHARE * spread.sqrt()) / ACROSS_PER_RADIUS
}

/// How bright a ring still is when it has had `spread` of its life, 0–1: what it adds to
/// each colour of the picture, from 0.3 down to 0.
#[must_use]
pub fn ring_glow(spread: f64) -> f64 {
  STARTING_GLOW * pow(1.0 - spread, FADING_POWER)
}
