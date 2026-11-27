//! A flame: a campfire's, or a hearth's.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::bone::Bone;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg};

/// The bones of a flame: one, stretched each frame as the fire flares and burns down
/// (`rules::people::flame_size`).
#[must_use]
pub(crate) fn flame_bones() -> Vec<Bone> {
  vec![Bone::BODY]
}

/// The tongues of a flame, each (middle, half-size, colour): an orange outer flame, a
/// yellow one inside it and a white-hot core, tallest in the middle with two lower
/// beside. The browser's flame is one cone 0.6 m tall of `#ffb347` on the fire.
const TONGUES: [(Vec3, Vec3, [u8; 3]); 5] = [
  (
    Vec3::new(0.0, 0.3, 0.0),
    Vec3::new(0.17, 0.3, 0.17),
    [0xff, 0x8a, 0x30],
  ),
  (
    Vec3::new(0.09, 0.2, 0.05),
    Vec3::new(0.09, 0.2, 0.09),
    [0xff, 0x7a, 0x28],
  ),
  (
    Vec3::new(-0.08, 0.18, -0.06),
    Vec3::new(0.09, 0.18, 0.09),
    [0xff, 0x7a, 0x28],
  ),
  (
    Vec3::new(0.0, 0.22, 0.0),
    Vec3::new(0.11, 0.21, 0.11),
    [0xff, 0xb3, 0x47],
  ),
  (
    Vec3::new(0.0, 0.12, 0.0),
    Vec3::new(0.07, 0.11, 0.07),
    [0xff, 0xe8, 0xb0],
  ),
];

/// A flame standing on y = 0: its tongues glow with the accent's strength.
#[must_use]
pub(crate) fn flame(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();

  for (at, size, color) in TONGUES {
    mesh.add(
      &egg(&detail, at, size, NEAR_CUTS - 2),
      &Paint::new(color, Surface::Glow),
      Shading::Round,
      Hung::on(0),
    );
  }

  mesh
}
