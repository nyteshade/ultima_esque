//! One stride, sliding along whatever blocks it. Mirrors `move` in
//! `renderer/collision.js` (`move` is a keyword in Rust).

use world::WorldSampler;
use world::js_number::{hypot, max};

use super::collision::Collision;
use super::sidesteps::SIDESTEPS;
use crate::spot::Spot;

/// How far either side of the avatar the blocked values are read to find which way the
/// ground is shut, in tiles. Same value as `probe` in collision.js.
const PROBE: f64 = 0.2;

/// The shortest slope of the blocked values that still says which way the ground is
/// shut. Same value as `length > 1e-6` in collision.js.
const FLATTEST_SLOPE: f64 = 1e-6;

impl Collision {
  /// Applies a step of `dx`, `dy` tiles from `x`, `y`, sliding along whatever blocks it.
  /// Returns the new position, which is the old one when there is no way on.
  ///
  /// The step is tried whole, then turned a little to either side (round something
  /// small, such as a tree trunk), then with the part that goes into blocked ground
  /// taken off, then along each axis alone.
  #[must_use]
  pub fn step(&self, sampler: &WorldSampler<'_>, x: f64, y: f64, dx: f64, dy: f64) -> Spot {
    // Something set down inside a tree or a boulder must be able to walk out of it, so
    // from in there trees and boulders don't count.
    let among_props = self.in_prop(x, y);
    let blocked =
      |px: f64, py: f64| self.closed(sampler, px, py) || (!among_props && self.in_prop(px, py));

    if !blocked(x + dx, y + dy) {
      return Spot {
        x: x + dx,
        y: y + dy,
      };
    }

    // Step round something small by trying the same stride a little to either side
    // before giving ground.
    for [cos, sin] in SIDESTEPS {
      let sx = dx * cos - dy * sin;
      let sy = dx * sin + dy * cos;

      if !blocked(x + sx, y + sy) {
        return Spot {
          x: x + sx,
          y: y + sy,
        };
      }
    }

    let gx = sampler.blocked_at(x + PROBE, y) - sampler.blocked_at(x - PROBE, y);
    let gy = sampler.blocked_at(x, y + PROBE) - sampler.blocked_at(x, y - PROBE);
    let length = hypot(gx, gy);

    if length > FLATTEST_SLOPE {
      let into = max(0.0, (dx * gx + dy * gy) / length);
      let sx = dx - into * gx / length;
      let sy = dy - into * gy / length;

      if !blocked(x + sx, y + sy) {
        return Spot {
          x: x + sx,
          y: y + sy,
        };
      }
    }

    if !blocked(x + dx, y) {
      return Spot { x: x + dx, y };
    }

    if !blocked(x, y + dy) {
      return Spot { x, y: y + dy };
    }

    Spot { x, y }
  }
}
