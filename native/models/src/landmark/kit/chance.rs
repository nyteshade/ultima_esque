//! The seeded draws a landmark or yard model is varied by.

use std::f64::consts::TAU;

use world::rng::{Mulberry32, hash_ints};

use crate::number::{hashable, real, whole};

/// The world's seeded generator with the few draws a builder needs. Every stone's size,
/// every leaf's turn comes through here, so the same model is always built the same.
#[derive(Debug, Clone)]
pub(crate) struct Chance {
  /// The generator.
  rng: Mulberry32,
}

impl Chance {
  /// Draws for one part of a model: `seed` names the model, `salt` the part, so adding a
  /// draw to one part does not reshuffle another.
  pub(crate) fn new(seed: u32, salt: u32) -> Self {
    Self {
      rng: Mulberry32::new(hash_ints(&[hashable(seed), hashable(salt)])),
    }
  }

  /// A number in `[0, 1)`.
  pub(crate) fn unit(&mut self) -> f64 {
    self.rng.next_f64()
  }

  /// A number in `[low, high)`.
  pub(crate) fn between(&mut self, low: f64, high: f64) -> f64 {
    low + (high - low) * self.unit()
  }

  /// A number in `[-reach, reach)`.
  pub(crate) fn about(&mut self, reach: f64) -> f64 {
    self.between(-reach, reach)
  }

  /// An angle anywhere round the circle, in radians.
  pub(crate) fn angle(&mut self) -> f64 {
    self.between(0.0, TAU)
  }

  /// A whole number in `[0, count)`; zero when `count` is zero.
  pub(crate) fn below(&mut self, count: usize) -> usize {
    whole(self.unit() * real(count)).min(count.saturating_sub(1))
  }

  /// A fresh seed for something built apart from the rest: one stone's face.
  pub(crate) fn seed(&mut self) -> u32 {
    world::js_number::to_uint32(self.unit() * world::js_number::TWO_POW_32)
  }

  /// A brightness to multiply a colour by, within `reach` of 1: the difference between
  /// one board, stone or leaf and the next.
  pub(crate) fn tone(&mut self, reach: f64) -> f64 {
    1.0 + self.about(reach)
  }
}
