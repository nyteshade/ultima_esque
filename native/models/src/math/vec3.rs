//! A point or a direction in a model's space.

use std::ops::{Add, Mul, Neg, Sub};

/// Below this length, in metres, a vector has no direction worth keeping: a thousandth of
/// a millimetre, far under anything a model is built to.
const NO_LENGTH: f64 = 1e-9;

/// A point or a direction, in metres: x to the east, y up, z to the south.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
  /// East.
  pub x: f64,
  /// Up.
  pub y: f64,
  /// South.
  pub z: f64,
}

impl Vec3 {
  /// The origin, or no direction at all.
  pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
  /// One metre east.
  pub const X: Self = Self::new(1.0, 0.0, 0.0);
  /// One metre up.
  pub const Y: Self = Self::new(0.0, 1.0, 0.0);
  /// One metre south.
  pub const Z: Self = Self::new(0.0, 0.0, 1.0);

  /// The point `x` east, `y` up and `z` south of the origin.
  #[must_use]
  pub const fn new(x: f64, y: f64, z: f64) -> Self {
    Self { x, y, z }
  }

  /// How far the two directions agree: the product of their lengths and the cosine of the
  /// angle between them.
  #[must_use]
  pub fn dot(self, other: Self) -> f64 {
    self.x * other.x + self.y * other.y + self.z * other.z
  }

  /// A direction square to both, by the right-hand rule: `X.cross(Y)` is `Z`.
  #[must_use]
  pub fn cross(self, other: Self) -> Self {
    Self::new(
      self.y * other.z - self.z * other.y,
      self.z * other.x - self.x * other.z,
      self.x * other.y - self.y * other.x,
    )
  }

  /// Length, in metres.
  #[must_use]
  pub fn length(self) -> f64 {
    self.dot(self).sqrt()
  }

  /// The same direction, one metre long. A vector with no length gives `fallback`, so a
  /// builder never divides by zero.
  #[must_use]
  pub fn unit_or(self, fallback: Self) -> Self {
    let length = self.length();

    if length < NO_LENGTH {
      fallback
    } else {
      self * (1.0 / length)
    }
  }

  /// The point `share` of the way from here to `other`: 0 is here, 1 is there.
  #[must_use]
  pub fn lerp(self, other: Self, share: f64) -> Self {
    self + (other - self) * share
  }

  /// Each part multiplied by the matching part of `by`: a stretch along the three axes.
  #[must_use]
  pub fn stretched(self, by: Self) -> Self {
    Self::new(self.x * by.x, self.y * by.y, self.z * by.z)
  }

  /// Turned about the vertical axis by `angle` radians: a quarter turn carries south (+z)
  /// to east (+x), as a compass bearing does seen from above with north at -z.
  #[must_use]
  pub fn turned_y(self, angle: f64) -> Self {
    let (sin, cos) = angle.sin_cos();

    Self::new(
      self.x * cos + self.z * sin,
      self.y,
      self.z * cos - self.x * sin,
    )
  }

  /// Turned about `axis` (one metre long) by `angle` radians, by the right-hand rule.
  /// Rodrigues' rotation formula.
  #[must_use]
  pub fn turned_about(self, axis: Self, angle: f64) -> Self {
    let (sin, cos) = angle.sin_cos();

    self * cos + axis.cross(self) * sin + axis * (axis.dot(self) * (1.0 - cos))
  }

  /// Any direction square to this one, one metre long: the start of a frame around a
  /// branch or a path.
  #[must_use]
  pub fn any_square(self) -> Self {
    let other = if self.x.abs() < self.y.abs().min(self.z.abs()) + NO_LENGTH {
      Self::X
    } else if self.y.abs() < self.z.abs() {
      Self::Y
    } else {
      Self::Z
    };

    self.cross(other).unit_or(Self::X)
  }
}

impl Add for Vec3 {
  type Output = Self;

  fn add(self, other: Self) -> Self {
    Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
  }
}

impl Sub for Vec3 {
  type Output = Self;

  fn sub(self, other: Self) -> Self {
    Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
  }
}

impl Mul<f64> for Vec3 {
  type Output = Self;

  fn mul(self, factor: f64) -> Self {
    Self::new(self.x * factor, self.y * factor, self.z * factor)
  }
}

impl Neg for Vec3 {
  type Output = Self;

  fn neg(self) -> Self {
    Self::new(-self.x, -self.y, -self.z)
  }
}
