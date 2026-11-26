//! The seeded choices a prop is grown from.

use std::f64::consts::TAU;

use world::rng::{Mulberry32, hash_ints};

use crate::math::Vec3;
use crate::number::{hashable, whole};

/// The world's seeded generator, with the few draws a grower needs: a number in a range,
/// an angle, a direction. Every prop's variation comes through here, so the same seed
/// always grows the same thing.
#[derive(Debug, Clone)]
pub(super) struct Dice {
  /// The generator.
  rng: Mulberry32,
}

impl Dice {
  /// Dice for one prop, started from its seed. `salt` sets apart the parts of a model
  /// that draw their own runs (a rock's shape and its chips), so adding a draw to one
  /// does not reshuffle the other.
  pub(super) fn new(seed: u32, salt: i32) -> Self {
    Self {
      rng: Mulberry32::new(hash_ints(&[hashable(seed), salt])),
    }
  }

  /// A number in `[0, 1)`.
  pub(super) fn unit(&mut self) -> f64 {
    self.rng.next_f64()
  }

  /// A number in `[low, high)`.
  pub(super) fn between(&mut self, low: f64, high: f64) -> f64 {
    low + (high - low) * self.unit()
  }

  /// An angle anywhere round the circle, in radians.
  pub(super) fn angle(&mut self) -> f64 {
    self.between(0.0, TAU)
  }

  /// A whole number in `[0, count)`; zero when `count` is zero.
  pub(super) fn below(&mut self, count: usize) -> usize {
    whole(self.unit() * crate::number::real(count)).min(count.saturating_sub(1))
  }

  /// A fresh seed for something grown apart from the rest: a lump's swellings.
  pub(super) fn seed(&mut self) -> u32 {
    world::js_number::to_uint32(self.unit() * world::js_number::TWO_POW_32)
  }

  /// A direction anywhere on the sphere, one metre long, even over its surface.
  pub(super) fn direction(&mut self) -> Vec3 {
    let height = self.between(-1.0, 1.0);
    let turn = self.angle();
    let ring = (1.0 - height * height).max(0.0).sqrt();

    Vec3::new(ring * turn.cos(), height, ring * turn.sin())
  }
}
