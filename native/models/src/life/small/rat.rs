//! A rat of the dungeons.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::bone::Bone;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb};
use super::paints::EYE_DARK;

/// The bones of a rat: its body alone, which the vermin rule turns as it scurries.
#[must_use]
pub(crate) fn rat_bones() -> Vec<Bone> {
  vec![Bone::BODY]
}

/// A brown rat's fur, and the pink of its ears, feet and tail.
const FUR: [u8; 3] = [0x5a, 0x4c, 0x40];
/// See [`FUR`].
const PINK: [u8; 3] = [0xb8, 0x8a, 0x80];

/// The body, the haunch and the head: (middle, half-size). A brown rat's body is about
/// 22 cm long and its tail as long again.
const BODY: (Vec3, Vec3) = (Vec3::new(0.0, 0.045, 0.01), Vec3::new(0.034, 0.033, 0.07));
/// See [`BODY`].
const HAUNCH: (Vec3, Vec3) = (Vec3::new(0.0, 0.043, -0.045), Vec3::new(0.038, 0.037, 0.05));
/// See [`BODY`].
const HEAD: (Vec3, Vec3) = (Vec3::new(0.0, 0.042, 0.085), Vec3::new(0.021, 0.021, 0.042));
/// Each ear, eye and foot on the +x side: (middle, half-size or radius).
const EAR: (Vec3, Vec3) = (
  Vec3::new(0.016, 0.064, 0.075),
  Vec3::new(0.009, 0.011, 0.003),
);
/// See [`EAR`].
const EYE: (Vec3, f64) = (Vec3::new(0.014, 0.05, 0.1), 0.004);
/// See [`EAR`].
const FEET: [(Vec3, Vec3); 2] = [
  (
    Vec3::new(0.022, 0.006, 0.05),
    Vec3::new(0.008, 0.006, 0.014),
  ),
  (
    Vec3::new(0.028, 0.006, -0.05),
    Vec3::new(0.009, 0.006, 0.022),
  ),
];
/// The tail, from the rump along the floor, tapering.
const TAIL: [(Vec3, f64); 4] = [
  (Vec3::new(0.0, 0.035, -0.09), 0.008),
  (Vec3::new(0.0, 0.015, -0.15), 0.006),
  (Vec3::new(0.02, 0.005, -0.23), 0.004),
  (Vec3::new(0.04, 0.004, -0.3), 0.001),
];

/// A rat on y = 0, facing +z, in its own colours.
#[must_use]
pub(crate) fn rat(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();
  let fur = Paint::new(FUR, Surface::Cloth).shaded(0.3);
  let pink = Paint::new(PINK, Surface::Plain);
  let hung = Hung::on(0);
  let round = Shading::Round;

  for (at, size) in [BODY, HAUNCH, HEAD] {
    mesh.add(&egg(&detail, at, size, NEAR_CUTS - 2), &fur, round, hung);
  }

  mesh.add(&limb(&detail, &TAIL, 6), &pink, round, hung);

  for side in [-1.0, 1.0] {
    let mirror = |at: Vec3| Vec3::new(at.x * side, at.y, at.z);

    if detail.shows(EYE.1 * 2.0) {
      mesh.add(
        &egg(&detail, mirror(EAR.0), EAR.1, NEAR_CUTS - 2),
        &pink,
        round,
        hung,
      );
      mesh.add(
        &egg(
          &detail,
          mirror(EYE.0),
          Vec3::new(1.0, 1.0, 1.0) * EYE.1,
          NEAR_CUTS - 2,
        ),
        &Paint::new(EYE_DARK, Surface::Glass),
        round,
        hung,
      );

      for (at, size) in FEET {
        mesh.add(
          &egg(&detail, mirror(at), size, NEAR_CUTS - 2),
          &pink,
          round,
          hung,
        );
      }
    }
  }

  mesh
}
