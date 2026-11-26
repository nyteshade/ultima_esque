//! The seeded random number generator. Mirrors `mulberry32` in `shared/rng.mjs`.

use crate::js_number::{TWO_POW_32, imul};

/// Added to the state on every draw: the published mulberry32 increment. Same value as
/// `0x6d2b79f5` in rng.mjs.
const INCREMENT: u32 = 0x6d2b_79f5;

/// First shift of the published mulberry32 mix. Same value as `>>> 15` in rng.mjs.
const SHIFT_A: u32 = 15;

/// Makes the first multiplier odd. Same value as `| 1` in rng.mjs.
const ODD_A: u32 = 1;

/// Second shift of the mix. Same value as `>>> 7` in rng.mjs.
const SHIFT_B: u32 = 7;

/// Makes the second multiplier odd. Same value as `| 61` in rng.mjs.
const ODD_B: u32 = 61;

/// Last shift of the mix. Same value as `>>> 14` in rng.mjs.
const SHIFT_C: u32 = 14;

/// A small, fast, seedable random number generator.
///
/// The JavaScript version returns a closure over its state; this holds the state and
/// [`Mulberry32::next_f64`] is the call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mulberry32 {
  /// The running 32-bit state; it steps by [`INCREMENT`] on every draw.
  state: u32,
}

impl Mulberry32 {
  /// Starts a generator. JavaScript takes any number and converts it with `>>> 0`; a
  /// caller holding an `f64` converts it with [`crate::js_number::to_uint32`] first.
  pub fn new(seed: u32) -> Self {
    Self { state: seed }
  }

  /// The next float in `[0, 1)`.
  pub fn next_f64(&mut self) -> f64 {
    self.state = self.state.wrapping_add(INCREMENT);

    let mut t = self.state;

    t = imul(t ^ (t >> SHIFT_A), t | ODD_A);
    // In rng.mjs the sum `t + Math.imul(...)` is a double that `^=` then wraps to 32
    // bits, which is a wrapping add.
    t ^= t.wrapping_add(imul(t ^ (t >> SHIFT_B), t | ODD_B));

    f64::from(t ^ (t >> SHIFT_C)) / TWO_POW_32
  }
}
