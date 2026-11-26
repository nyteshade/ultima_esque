//! Where a part sits within its model: a move, a turn and a stretch in one.

use super::vec3::Vec3;

/// A placement: the three axes a part's own x, y and z are carried to, and where its
/// origin lands. Built up by chaining, each step applied after the ones before it:
/// `Frame::IDENTITY.scaled(s).turned_y(a).moved(p)` stretches, then turns, then moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
  /// Where the part's +x axis points, with its stretch.
  pub x: Vec3,
  /// Where the part's +y axis points, with its stretch.
  pub y: Vec3,
  /// Where the part's +z axis points, with its stretch.
  pub z: Vec3,
  /// Where the part's origin lands, in metres.
  pub origin: Vec3,
}

impl Frame {
  /// Leaves a part where it is.
  pub const IDENTITY: Self = Self {
    x: Vec3::X,
    y: Vec3::Y,
    z: Vec3::Z,
    origin: Vec3::ZERO,
  };

  /// A placement that only moves a part to `origin`.
  #[must_use]
  pub const fn at(origin: Vec3) -> Self {
    Self {
      origin,
      ..Self::IDENTITY
    }
  }

  /// A placement whose +y axis runs along `up` (one metre long), with the other two axes
  /// square to it: stands a part built upright along any direction.
  #[must_use]
  pub fn along(up: Vec3, origin: Vec3) -> Self {
    let x = up.any_square();

    Self {
      x,
      y: up,
      z: x.cross(up),
      origin,
    }
  }

  /// Where a point of the part ends up.
  #[must_use]
  pub fn point(&self, local: Vec3) -> Vec3 {
    self.direction(local) + self.origin
  }

  /// Where a direction of the part ends up: turned and stretched, not moved.
  #[must_use]
  pub fn direction(&self, local: Vec3) -> Vec3 {
    self.x * local.x + self.y * local.y + self.z * local.z
  }

  /// This placement, then moved by `by` metres.
  #[must_use]
  pub fn moved(self, by: Vec3) -> Self {
    Self {
      origin: self.origin + by,
      ..self
    }
  }

  /// This placement, then turned about the vertical axis through the origin by `angle`
  /// radians (a quarter turn carries south to east).
  #[must_use]
  pub fn turned_y(self, angle: f64) -> Self {
    self.each(|axis| axis.turned_y(angle))
  }

  /// This placement, then turned about `axis` (one metre long) through the origin by
  /// `angle` radians, by the right-hand rule.
  #[must_use]
  pub fn turned_about(self, axis: Vec3, angle: f64) -> Self {
    self.each(|part| part.turned_about(axis, angle))
  }

  /// This placement, then stretched along the three axes of the model.
  #[must_use]
  pub fn scaled(self, by: Vec3) -> Self {
    self.each(|axis| axis.stretched(by))
  }

  /// This placement, then `outer` applied to the result.
  #[must_use]
  pub fn then(self, outer: &Self) -> Self {
    Self {
      x: outer.direction(self.x),
      y: outer.direction(self.y),
      z: outer.direction(self.z),
      origin: outer.point(self.origin),
    }
  }

  /// True when the placement mirrors the part, which turns its faces inside out unless
  /// their winding is reversed.
  #[must_use]
  pub fn mirrors(&self) -> bool {
    self.x.cross(self.y).dot(self.z) < 0.0
  }

  /// Applies one change to the three axes and the origin alike.
  fn each(self, change: impl Fn(Vec3) -> Vec3) -> Self {
    Self {
      x: change(self.x),
      y: change(self.y),
      z: change(self.z),
      origin: change(self.origin),
    }
  }
}
