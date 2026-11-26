//! Drawing numbers and directions from the world's seeded generator.

use std::f64::consts::TAU;

use world::rng::Mulberry32;

use crate::math::Vec3;

/// A number between `low` and `high`, evenly likely anywhere in between.
pub(super) fn between(rng: &mut Mulberry32, low: f64, high: f64) -> f64 {
  low + (high - low) * rng.next_f64()
}

/// A level direction, one metre long, evenly likely any way round.
pub(super) fn any_bearing(rng: &mut Mulberry32) -> Vec3 {
  let angle = TAU * rng.next_f64();

  Vec3::new(angle.cos(), 0.0, angle.sin())
}

/// A direction square to `axis` (one metre long), turned `angle` radians about it from
/// an arbitrary start: one spoke of a wheel on that axle.
pub(super) fn spoke(axis: Vec3, angle: f64) -> Vec3 {
  let first = axis.any_square();
  let second = axis.cross(first);

  first * angle.cos() + second * angle.sin()
}

/// The angle between successive leaves or branches round a stem that keeps any two from
/// lining up: 360° divided by the golden ratio squared, 137.5°, in radians.
pub(super) const GOLDEN_ANGLE: f64 = 2.399_963_229_728_653;
