//! A fish of the shallows.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::lathe;

use super::super::bone::Bone;
use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, wing};
use super::paints::{EYE_DARK, dyed_fur};

/// Where the tail is hinged, behind the body.
const TAIL_ROOT: Vec3 = Vec3::new(0.0, 0.0, -0.17);

/// The bones of a fish: its body and its tail, which the school rule swings
/// (`ShownFish::tail`).
#[must_use]
pub(crate) fn fish_bones() -> Vec<Bone> {
  vec![Bone::BODY, Bone::from(0, TAIL_ROOT)]
}

/// The body from the tail's root to the snout: (radius, place along it). The browser's
/// fish is a ball stretched to 0.46 m; this one is as long, deepest behind the head.
const BODY: [(f64, f64); 8] = [
  (0.0, -0.18),
  (0.018, -0.17),
  (0.04, -0.1),
  (0.07, 0.0),
  (0.085, 0.08),
  (0.075, 0.15),
  (0.045, 0.22),
  (0.0, 0.25),
];
/// How much narrower than deep the body is.
const FLAT: f64 = 0.42;
/// The silver of the belly and its place, under the dyed back.
const SILVER: [u8; 3] = [0xc8, 0xcc, 0xc8];
/// See [`SILVER`].
const BELLY: (Vec3, Vec3) = (Vec3::new(0.0, -0.025, 0.04), Vec3::new(0.033, 0.06, 0.17));
/// Each eye on the +x side, and its radius.
const EYE: (Vec3, f64) = (Vec3::new(0.022, 0.018, 0.19), 0.01);
/// The tail fin: height, chord at its root and at its spread edge, how far its edge is
/// swept; and the fin on the back.
const TAIL_FIN: [f64; 4] = [0.11, 0.05, 0.08, 0.03];
/// See [`TAIL_FIN`].
const BACK_FIN: (Vec3, [f64; 4]) = (Vec3::new(0.0, 0.07, 0.04), [0.05, 0.09, 0.03, 0.03]);
/// Thickness of a fin.
const FIN_THICKNESS: f64 = 0.004;

/// A fish swimming toward +z, its middle at the origin; its back in the skin dye.
#[must_use]
pub(crate) fn fish(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();
  let back = Hung::on(0).dyed(Dye::Skin);
  let body = lathe(&BODY, detail.sides(16)).placed(
    &Frame::IDENTITY
      .turned_about(Vec3::X, FRAC_PI_2)
      .scaled(Vec3::new(FLAT, 1.0, 1.0)),
  );

  mesh.add(&body, &dyed_fur(), Shading::Round, back);
  mesh.add(
    &egg(&detail, BELLY.0, BELLY.1, NEAR_CUTS - 2),
    &Paint::new(SILVER, Surface::Metal),
    Shading::Round,
    Hung::on(0),
  );

  for side in [-1.0, 1.0] {
    if detail.shows(EYE.1 * 2.0) {
      mesh.add(
        &egg(
          &detail,
          Vec3::new(EYE.0.x * side, EYE.0.y, EYE.0.z),
          Vec3::new(1.0, 1.0, 1.0) * EYE.1,
          NEAR_CUTS - 2,
        ),
        &Paint::new(EYE_DARK, Surface::Glass),
        Shading::Round,
        Hung::on(0),
      );
    }

    // Each lobe of the tail: a fin standing up or down from the tail's root, back.
    let [height, root, edge, sweep] = TAIL_FIN;
    let lobe = wing(height, root, edge, sweep, 0.0, FIN_THICKNESS, 3).placed(
      &Frame::IDENTITY
        .turned_about(Vec3::Z, FRAC_PI_2 * side)
        .moved(TAIL_ROOT + Vec3::new(0.0, 0.0, -root / 2.0)),
    );

    mesh.add(
      &lobe,
      &dyed_fur(),
      Shading::Soft,
      Hung::on(1).dyed(Dye::Skin),
    );
  }

  let (at, [height, root, edge, sweep]) = BACK_FIN;

  mesh.add(
    &wing(height, root, edge, sweep, 0.0, FIN_THICKNESS, 2)
      .placed(&Frame::IDENTITY.turned_about(Vec3::Z, FRAC_PI_2).moved(at)),
    &dyed_fur(),
    Shading::Soft,
    back,
  );

  mesh
}
