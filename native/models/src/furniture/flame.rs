//! A flame, shared by everything that burns.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::lathe;

use super::kit::Kit;
use super::palette::{flame, flame_heart};

/// Sides of a flame up close: a flame flickers, so a few flat sides read as licks.
const FLAME_SIDES: usize = 7;

/// Where a flame is widest, as a share of its height: low, like a candle's teardrop.
const BELLY_AT: f64 = 0.28;

/// How far up a flame its body ends and its paler tip begins, as a share of its height:
/// the bright tip is the top two fifths.
const TIP_FROM: f64 = 0.6;

impl Kit {
  /// Adds a teardrop flame standing on `at`, `radius` metres at its belly and `height`
  /// metres tall: an orange body under a paler tip.
  pub(super) fn flame(&mut self, at: Vec3, radius: f64, height: f64) {
    let sides = self.round_sides(FLAME_SIDES, radius);
    let neck = radius * (1.0 - TIP_FROM) / (1.0 - BELLY_AT);
    let body = [
      (0.0, 0.0),
      (radius, height * BELLY_AT),
      (neck, height * TIP_FROM),
    ];
    let tip = [(neck, height * TIP_FROM), (0.0, height)];

    self.solid(lathe(&body, sides).moved(at), &flame(), Shading::Soft);
    self.solid(lathe(&tip, sides).moved(at), &flame_heart(), Shading::Soft);
  }
}
