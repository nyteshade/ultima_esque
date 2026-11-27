//! The seeded chance every laid piece takes its own size, lift and tone from.

use world::rng::hash_ints;

use crate::number::{hashable, index};

/// The integer hash spans 2^32 values; dividing by it maps the hash onto 0–1.
const HASH_SPAN: f64 = 4_294_967_296.0;

/// A number from 0 up to (not including) 1 that depends only on `seed` and on the two
/// places given: the same course and the same stone always get the same one, so the same
/// plan is always the same building.
pub(in super::super) fn vary(seed: u32, first: usize, second: usize) -> f64 {
  f64::from(hash_ints(&[
    hashable(seed),
    hashable(index(first)),
    hashable(index(second)),
  ]))
    / HASH_SPAN
}

/// The value `share` of the way from `range.0` to `range.1`.
pub(in super::super) fn between(range: (f64, f64), share: f64) -> f64 {
  range.0 + (range.1 - range.0) * share
}
