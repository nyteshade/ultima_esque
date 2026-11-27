//! The space a broadleaf's crown fills.

use std::f64::consts::TAU;

use world::rng::Mulberry32;

use crate::math::Vec3;

/// How many broad swellings and hollows a crown's outline is given: the heads of its
/// main limbs. Same count as a boulder's in `shape::lump`, for the same reason: enough
/// that no two views match, few enough that each reads as a mass of its own.
const SWELLINGS: usize = 7;

/// How tightly a swelling is held to its own side of the crown: the power its
/// direction's agreement with a point's is raised to. Same value as `shape::lump`'s.
const SWELLING_FOCUS: i32 = 4;

/// The space a crown fills: two half-ellipsoids, one above and one below the height at
/// which the crown is widest, pushed out of round by a few swellings so that no two
/// individuals have the same outline.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Envelope {
  /// The middle of the crown at its widest height.
  pub(super) center: Vec3,
  /// How far the crown reaches sideways from its middle, in metres.
  pub(super) half_width: f64,
  /// How far the crown reaches above its widest height, in metres.
  pub(super) above: f64,
  /// How far it reaches below, in metres.
  pub(super) below: f64,
  /// Each swelling: the way it faces (one metre long) and how far it pushes the outline
  /// out (or, negative, in) as a share of the radius.
  swellings: Vec<(Vec3, f64)>,
}

impl Envelope {
  /// An envelope about `center` with swellings of up to `lumpiness` of the radius,
  /// drawn from `rng`.
  pub(super) fn new(
    center: Vec3,
    half_width: f64,
    above: f64,
    below: f64,
    lumpiness: f64,
    rng: &mut Mulberry32,
  ) -> Self {
    let swellings = (0..SWELLINGS)
      .map(|_| (any_direction(rng), lumpiness * (rng.next_f64() * 2.0 - 1.0)))
      .collect();

    Self {
      center,
      half_width,
      above,
      below,
      swellings,
    }
  }

  /// How far out the outline stands in the direction `toward` (one metre long), as a
  /// multiple of the plain ellipsoid.
  fn swell(&self, toward: Vec3) -> f64 {
    1.0
      + self
        .swellings
        .iter()
        .map(|&(facing, amount)| amount * toward.dot(facing).max(0.0).powi(SWELLING_FOCUS))
        .sum::<f64>()
  }

  /// A point in the crown's own measure: sideways in half-widths, up or down in the
  /// crown's reach that way.
  fn measured(&self, point: Vec3) -> Vec3 {
    let from = point - self.center;
    let reach = if from.y >= 0.0 {
      self.above
    } else {
      self.below
    };

    Vec3::new(
      from.x / self.half_width,
      from.y / reach,
      from.z / self.half_width,
    )
  }

  /// How deep in the crown a point is: 0 at its middle, 1 on its outline, more outside.
  pub(super) fn depth(&self, point: Vec3) -> f64 {
    let measured = self.measured(point);

    measured.length() / self.swell(measured.unit_or(Vec3::Y))
  }

  /// The point of the crown `depth` of the way out (0 its middle, 1 its outline) in the
  /// direction `toward` (one metre long, in the crown's own measure).
  pub(super) fn point(&self, toward: Vec3, depth: f64) -> Vec3 {
    let reach = if toward.y >= 0.0 {
      self.above
    } else {
      self.below
    };
    let out = depth * self.swell(toward);

    self.center
      + Vec3::new(
        toward.x * self.half_width * out,
        toward.y * reach * out,
        toward.z * self.half_width * out,
      )
  }

  /// A point of the crown drawn evenly from the shell between `inner` of the way out and
  /// the outline, leaving out the cone straight below the middle whose directions fall
  /// below `floor` (the sine of the angle below level): the hollow under a crown.
  pub(super) fn sample(&self, inner: f64, floor: f64, rng: &mut Mulberry32) -> Vec3 {
    let mut toward = any_direction(rng);

    for _ in 0..TRIES {
      if toward.y >= floor {
        break;
      }

      toward = any_direction(rng);
    }

    // Evenly by volume: the cube root spreads points as the shell's volume grows.
    let cube = inner.powi(3);
    let depth = (cube + (1.0 - cube) * rng.next_f64()).cbrt();

    self.point(toward, depth)
  }
}

/// How many times a direction is drawn again to find one above a crown's floor: the
/// chance all fail is under one in a thousand for a floor that leaves a tenth of the
/// directions.
const TRIES: usize = 64;

/// A direction, one metre long, evenly likely any way at all.
pub(super) fn any_direction(rng: &mut Mulberry32) -> Vec3 {
  let up = rng.next_f64() * 2.0 - 1.0;
  let around = TAU * rng.next_f64();
  let level = (1.0 - up * up).max(0.0).sqrt();

  Vec3::new(level * around.cos(), up, level * around.sin())
}
