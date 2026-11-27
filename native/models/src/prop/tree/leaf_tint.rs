//! How one tree's leaves differ in colour from another's of the same kind.

use world::rng::Mulberry32;

use crate::number::nearest;

use super::chance::between;

/// How much brighter or darker one tree's leaves are than its kind's, as a share either
/// way: trees on dry ground and in full sun carry paler, thinner leaves; those in damp
/// shade, darker ones.
const BRIGHTNESS: f64 = 0.12;

/// How far one tree's leaves lean toward yellow (or, the other way, toward blue-green),
/// as a share moved of the red and the blue: one oak flushes yellower than its
/// neighbour, a fir's needles are greyer or bluer from tree to tree.
const WARMTH: f64 = 0.1;

/// The largest a colour byte can be.
const FULL: f64 = 255.0;

/// One tree's own shift of its kind's leaf colours: how much brighter and how much
/// warmer, drawn from `rng`. The same draws give the same tint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LeafTint {
  /// The factor every channel is multiplied by.
  brightness: f64,
  /// How far red is raised and blue lowered, as a share of each (negative the other
  /// way).
  warmth: f64,
}

impl LeafTint {
  /// A tint drawn from `rng`.
  pub(super) fn drawn(rng: &mut Mulberry32) -> Self {
    Self {
      brightness: between(rng, 1.0 - BRIGHTNESS, 1.0 + BRIGHTNESS),
      warmth: between(rng, -WARMTH, WARMTH),
    }
  }

  /// `color` (three sRGB bytes) tinted.
  pub(super) fn of(&self, color: [u8; 3]) -> [u8; 3] {
    let [red, green, blue] = color.map(f64::from);
    let shifted = [red * (1.0 + self.warmth), green, blue * (1.0 - self.warmth)];

    shifted.map(|channel| {
      u8::try_from(nearest((channel * self.brightness).clamp(0.0, FULL))).unwrap_or(u8::MAX)
    })
  }
}
