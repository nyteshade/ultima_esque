//! A rectangular piece of a settlement's ground with a front on a street.

use crate::math::Vec3;

use super::facing::Facing;
use super::patch::Patch;

/// A rectangular piece of ground that fronts a street, a lane or a yard. Places in it
/// are given as metres `along` its front and metres `back` from it; `along` runs the way
/// a model's own +x does once the model is turned to face the lot's way, so a row of
/// houses laid by growing `along` reads left to right for someone inside looking out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lot {
  /// Where its front begins (`along` 0, `back` 0): metres east of the settlement's
  /// middle.
  pub(super) x: f64,
  /// The same point: metres south of the settlement's middle.
  pub(super) z: f64,
  /// The way its front faces.
  pub(super) facing: Facing,
  /// Its length along the front, in metres.
  pub(super) width: f64,
  /// How far back from the front it goes, in metres.
  pub(super) depth: f64,
}

impl Lot {
  /// The lot whose front is the `facing` edge of a rectangle of ground.
  pub(super) fn of_patch(patch: &Patch, facing: Facing) -> Self {
    let (x, z, width, depth) = match facing {
      Facing::South => (patch.west, patch.south, patch.width(), patch.depth()),
      Facing::North => (patch.east, patch.north, patch.width(), patch.depth()),
      Facing::East => (patch.east, patch.south, patch.depth(), patch.width()),
      Facing::West => (patch.west, patch.north, patch.depth(), patch.width()),
    };

    Self {
      x,
      z,
      facing,
      width,
      depth,
    }
  }

  /// Where a place in the lot is in the settlement, as (x, z).
  pub(super) fn at(&self, along: f64, back: f64) -> (f64, f64) {
    let turned = Vec3::new(along, 0.0, -back).turned_y(self.facing.turn());

    (self.x + turned.x, self.z + turned.z)
  }

  /// How far a thing built facing south is turned to face the lot's way, in radians.
  pub(super) fn turn(&self) -> f64 {
    self.facing.turn()
  }

  /// The part of the lot from `along.0` to `along.1` and from `back.0` to `back.1`, as
  /// a lot facing the same way.
  pub(super) fn part(&self, along: (f64, f64), back: (f64, f64)) -> Self {
    let (x, z) = self.at(along.0, back.0);

    Self {
      x,
      z,
      facing: self.facing,
      width: along.1 - along.0,
      depth: back.1 - back.0,
    }
  }

  /// The ground the lot covers.
  pub(super) fn patch(&self) -> Patch {
    Patch::between(self.at(0.0, 0.0), self.at(self.width, self.depth))
  }
}
