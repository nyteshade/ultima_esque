//! A gull at rest on a post.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::cone;

use super::super::bone::Bone;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, tilted_egg};
use super::paints::EYE_DARK;

/// The bones of a perched gull: its body alone, which the harbour rule shifts from foot
/// to foot (`gull_shift`).
#[must_use]
pub(crate) fn gull_bones() -> Vec<Bone> {
  vec![Bone::BODY]
}

/// A gull's white, the grey of its back and wings, the black of its wingtips and the
/// yellow of its bill and legs. The browser's gull is `#f1f0ea` and `#9aa0a6` with a
/// bill of `#e0a83a`.
const WHITE: [u8; 3] = [0xf1, 0xf0, 0xea];
/// See [`WHITE`].
const GREY: [u8; 3] = [0x9a, 0xa0, 0xa6];
/// See [`WHITE`].
const BLACK: [u8; 3] = [0x1e, 0x1e, 0x20];
/// See [`WHITE`].
const BILL: [u8; 3] = [0xe0, 0xa8, 0x3a];
/// The red spot near the tip of the lower bill.
const BILL_SPOT: [u8; 3] = [0xc0, 0x3a, 0x2a];

/// Breast and belly, the folded wings over the back, the wingtips crossed over the tail,
/// the head: (middle, half-size), the gull standing on y = 0. The browser's gull stands
/// 0.1 m above its perch on no legs; this one stands on its own.
const BODY: (Vec3, Vec3) = (Vec3::new(0.0, 0.2, 0.0), Vec3::new(0.095, 0.095, 0.185));
/// See [`BODY`].
const WINGS: (Vec3, Vec3) = (Vec3::new(0.0, 0.235, -0.035), Vec3::new(0.1, 0.07, 0.2));
/// See [`BODY`].
const WINGTIPS: (Vec3, Vec3) = (Vec3::new(0.0, 0.232, -0.215), Vec3::new(0.045, 0.026, 0.1));
/// See [`BODY`].
const HEAD: (Vec3, Vec3) = (Vec3::new(0.0, 0.335, 0.15), Vec3::new(0.05, 0.052, 0.06));
/// How far the wingtips lie tipped down behind, in radians.
const WINGTIP_DIP: f64 = 0.25;
/// The bill: where it starts, its radius and length; and the spot on it.
const BILL_AT: (Vec3, f64, f64) = (Vec3::new(0.0, 0.325, 0.2), 0.013, 0.07);
/// See [`BILL_AT`].
const BILL_SPOT_AT: (Vec3, f64) = (Vec3::new(0.0, 0.317, 0.245), 0.006);
/// Each eye: its middle on the +x side and radius.
const EYE: (Vec3, f64) = (Vec3::new(0.038, 0.348, 0.175), 0.006);
/// Each leg, from under the body to the foot, and its radius; the foot's half-size.
const LEG: [Vec3; 2] = [Vec3::new(0.03, 0.13, 0.0), Vec3::new(0.03, 0.008, 0.015)];
/// See [`LEG`].
const LEG_RADIUS: f64 = 0.007;
/// See [`LEG`].
const FOOT: Vec3 = Vec3::new(0.022, 0.006, 0.035);

/// A gull standing on y = 0, facing +z, in its own colours.
#[must_use]
pub(crate) fn gull(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();
  let round = Shading::Round;
  let hung = Hung::on(0);
  let feathers = |color| Paint::new(color, Surface::Cloth).shaded(0.25);

  mesh.add(
    &egg(&detail, BODY.0, BODY.1, NEAR_CUTS - 1),
    &feathers(WHITE),
    round,
    hung,
  );
  mesh.add(
    &egg(&detail, WINGS.0, WINGS.1, NEAR_CUTS - 1),
    &feathers(GREY),
    round,
    hung,
  );
  mesh.add(
    &tilted_egg(
      &detail,
      WINGTIPS.0,
      WINGTIPS.1,
      Vec3::X,
      WINGTIP_DIP,
      NEAR_CUTS - 2,
    ),
    &feathers(BLACK),
    round,
    hung,
  );
  mesh.add(
    &egg(&detail, HEAD.0, HEAD.1, NEAR_CUTS - 1),
    &feathers(WHITE),
    round,
    hung,
  );
  mesh.add(
    &cone(BILL_AT.1, BILL_AT.2, detail.sides(8)).placed(
      &Frame::IDENTITY
        .turned_about(Vec3::X, FRAC_PI_2)
        .moved(BILL_AT.0),
    ),
    &Paint::new(BILL, Surface::Plain),
    Shading::Soft,
    hung,
  );

  if detail.shows(BILL_SPOT_AT.1 * 2.0) {
    mesh.add(
      &egg(
        &detail,
        BILL_SPOT_AT.0,
        Vec3::new(1.0, 1.0, 1.0) * BILL_SPOT_AT.1,
        NEAR_CUTS - 2,
      ),
      &Paint::new(BILL_SPOT, Surface::Plain),
      round,
      hung,
    );
  }

  for side in [-1.0, 1.0] {
    let mirror = |at: Vec3| Vec3::new(at.x * side, at.y, at.z);

    if detail.shows(EYE.1 * 2.0) {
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
    }

    mesh.add(
      &limb(
        &detail,
        &[(mirror(LEG[0]), LEG_RADIUS), (mirror(LEG[1]), LEG_RADIUS)],
        6,
      ),
      &Paint::new(BILL, Surface::Plain),
      round,
      hung,
    );
    mesh.add(
      &egg(
        &detail,
        mirror(LEG[1]) + Vec3::new(0.0, 0.0, FOOT.z * 0.6),
        FOOT,
        NEAR_CUTS - 2,
      ),
      &Paint::new(BILL, Surface::Plain),
      round,
      hung,
    );
  }

  mesh
}
