//! A rectangle of a settlement's ground, square to its axes.

use crate::math::Vec3;
use crate::mesh::Bounds;
use crate::model::Collider;

/// A rectangle of ground square to the settlement's axes, in metres east (x) and south
/// (z) of its middle. Everything in a settlement stands at a whole quarter turn or is
/// round, so the ground a thing takes is such a rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Patch {
  /// Its west edge.
  pub(super) west: f64,
  /// Its east edge.
  pub(super) east: f64,
  /// Its north edge.
  pub(super) north: f64,
  /// Its south edge.
  pub(super) south: f64,
}

impl Patch {
  /// The rectangle between two corners, given in either order.
  pub(super) fn between(from: (f64, f64), to: (f64, f64)) -> Self {
    Self {
      west: from.0.min(to.0),
      east: from.0.max(to.0),
      north: from.1.min(to.1),
      south: from.1.max(to.1),
    }
  }

  /// The rectangle about a middle, `half_x` and `half_z` each way.
  pub(super) fn about(x: f64, z: f64, half_x: f64, half_z: f64) -> Self {
    Self::between((x - half_x, z - half_z), (x + half_x, z + half_z))
  }

  /// The ground under the box square to the axes that holds a collision outline.
  pub(super) fn under(outline: &Collider) -> Self {
    let (half_x, half_z) = outline.half_extent();

    Self::about(outline.x, outline.z, half_x, half_z)
  }

  /// The ground under a model's bounding box once the model is turned by `turn` and
  /// stood at (`x`, `z`).
  pub(super) fn under_box(bounds: &Bounds, x: f64, z: f64, turn: f64) -> Self {
    let outline = Collider::rect(
      f64::midpoint(bounds.min[0], bounds.max[0]),
      f64::midpoint(bounds.min[2], bounds.max[2]),
      (bounds.max[0] - bounds.min[0]) / 2.0,
      (bounds.max[2] - bounds.min[2]) / 2.0,
      bounds.max[1],
    );

    Self::under(&outline.placed(turn, Vec3::new(x, 0.0, z)))
  }

  /// The rectangle grown by `by` metres all round (drawn in, for a negative `by`).
  pub(super) fn grown(&self, by: f64) -> Self {
    Self {
      west: self.west - by,
      east: self.east + by,
      north: self.north - by,
      south: self.south + by,
    }
  }

  /// True when the two rectangles overlap by more than `slack` metres both ways.
  pub(super) fn overlaps(&self, other: &Self, slack: f64) -> bool {
    self.west < other.east - slack
      && other.west < self.east - slack
      && self.north < other.south - slack
      && other.north < self.south - slack
  }

  /// True when the whole rectangle lies inside `outer`.
  pub(super) fn within(&self, outer: &Self) -> bool {
    self.west >= outer.west
      && self.east <= outer.east
      && self.north >= outer.north
      && self.south <= outer.south
  }

  /// Its size along x, in metres.
  pub(super) fn width(&self) -> f64 {
    self.east - self.west
  }

  /// Its size along z, in metres.
  pub(super) fn depth(&self) -> f64 {
    self.south - self.north
  }

  /// Its middle, as (x, z).
  pub(super) fn middle(&self) -> (f64, f64) {
    (
      f64::midpoint(self.west, self.east),
      f64::midpoint(self.north, self.south),
    )
  }
}
