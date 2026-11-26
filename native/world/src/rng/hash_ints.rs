//! The integer hash behind the noise and every seeded placement. Mirrors `hashInts` in
//! `shared/rng.mjs`.

use crate::js_number::imul;

/// Where the hash starts: 2^32 divided by the golden ratio. Same value as `0x9e3779b9`
/// in rng.mjs.
const START: u32 = 0x9e37_79b9;

/// First multiplier, from the MurmurHash3 32-bit finalizer. Same value as `0x85ebca6b`
/// in rng.mjs.
const MULTIPLIER_A: u32 = 0x85eb_ca6b;

/// Second multiplier, from the MurmurHash3 32-bit finalizer. Same value as `0xc2b2ae35`
/// in rng.mjs.
const MULTIPLIER_B: u32 = 0xc2b2_ae35;

/// Bits to shift by after the first multiply. Same value as `>>> 13` in rng.mjs.
const SHIFT_A: u32 = 13;

/// Bits to shift by after the second multiply. Same value as `>>> 16` in rng.mjs.
const SHIFT_B: u32 = 16;

/// Mixes any number of integers into one unsigned 32-bit hash. Order matters.
///
/// JavaScript passes numbers and converts each with `| 0`; a caller holding an `f64`
/// converts it with [`crate::js_number::to_int32`] first.
pub fn hash_ints(values: &[i32]) -> u32 {
  let mut h = START;

  for &value in values {
    h = imul(h ^ value.cast_unsigned(), MULTIPLIER_A);
    h ^= h >> SHIFT_A;
    h = imul(h, MULTIPLIER_B);
    h ^= h >> SHIFT_B;
  }

  h
}
