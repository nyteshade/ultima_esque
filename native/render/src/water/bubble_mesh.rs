//! The ball one bubble is drawn as.

use std::f64::consts::PI;

use rules::character::Shape;

use crate::figure::Solid;
use crate::narrow::narrow;

/// Faces round a bubble. Same value as the `8` of `SphereGeometry(1, 8, 6)` in bubbles.js.
const FACES_ROUND: u32 = 8;

/// Rings of faces from a bubble's top to its bottom. Same value as the `6` of
/// `SphereGeometry(1, 8, 6)` in bubbles.js.
const RINGS_DOWN: u32 = 6;

/// A ball of radius 1 with few faces, ready to upload: every bubble is this, made as large
/// as the bubble is. Plain data, built without a GPU. On a ball of radius 1 a corner's
/// place is also the way its surface faces.
#[derive(Debug, Clone, PartialEq)]
pub struct BubbleMesh {
  /// The corners, each as east, up and south of the ball's middle, at a distance of 1.
  pub corners: Vec<[f32; 3]>,
  /// The triangles, three corners each, wound counter-clockwise seen from outside.
  pub indices: Vec<u16>,
}

impl BubbleMesh {
  /// The ball of bubbles.js: eight faces round and six down.
  #[must_use]
  pub fn build() -> Self {
    let solid = Solid::of(Shape::Sphere {
      radius: 1.0,
      width_segments: FACES_ROUND,
      height_segments: RINGS_DOWN,
      polar_reach: PI,
    });

    Self {
      corners: solid
        .positions
        .iter()
        .map(|corner| corner.map(narrow))
        .collect(),
      // A ball of so few faces has a few dozen corners.
      indices: solid
        .triangles
        .iter()
        .flatten()
        .map(|corner| u16::try_from(*corner).unwrap_or(0))
        .collect(),
    }
  }
}
