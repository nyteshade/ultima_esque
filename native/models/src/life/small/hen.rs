//! A hen.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::cone;

use super::super::bone::Bone;
use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, tilted_egg, wing};
use super::paints::{EYE_DARK, dyed_fur};

/// The bones of a hen: its body alone, which the yard rule tips forward as it pecks
/// (`YardAnimal::nod`).
#[must_use]
pub(crate) fn hen_bones() -> Vec<Bone> {
  vec![Bone::BODY]
}

/// The red of the comb and wattles, the yellow of the beak and legs. The browser hen's
/// comb is `#b5352a`.
const RED: [u8; 3] = [0xb5, 0x35, 0x2a];
/// See [`RED`].
const YELLOW: [u8; 3] = [0xd8, 0xa8, 0x3a];

/// The body, the breast, each folded wing and the head: (middle, half-size). The
/// browser's hen is a ball of 0.13 m 0.17 m up; this one is the same size.
const BODY: (Vec3, Vec3) = (Vec3::new(0.0, 0.2, -0.01), Vec3::new(0.105, 0.1, 0.15));
/// See [`BODY`].
const BREAST: (Vec3, Vec3) = (Vec3::new(0.0, 0.21, 0.07), Vec3::new(0.085, 0.09, 0.08));
/// See [`BODY`].
const WING: (Vec3, Vec3) = (Vec3::new(0.085, 0.215, -0.02), Vec3::new(0.03, 0.065, 0.11));
/// See [`BODY`].
const HEAD: (Vec3, Vec3) = (Vec3::new(0.0, 0.335, 0.13), Vec3::new(0.038, 0.042, 0.045));
/// The neck from the breast to the head, and its radius.
const NECK: [Vec3; 2] = [Vec3::new(0.0, 0.24, 0.09), Vec3::new(0.0, 0.32, 0.125)];
/// See [`NECK`].
const NECK_RADIUS: f64 = 0.04;
/// The tail: a fan of feathers standing up at the back, its height, chord at its root
/// and at its edge, and where it rises from.
const TAIL: ([f64; 3], Vec3) = ([0.15, 0.08, 0.13], Vec3::new(0.0, 0.25, -0.13));
/// How far the tail leans back from upright, in radians.
const TAIL_LEAN: f64 = 0.6;
/// The comb along the top of the head, and each wattle under the beak.
const COMB: (Vec3, Vec3) = (Vec3::new(0.0, 0.378, 0.135), Vec3::new(0.008, 0.024, 0.032));
/// See [`COMB`].
const WATTLE: (Vec3, Vec3) = (
  Vec3::new(0.008, 0.302, 0.158),
  Vec3::new(0.008, 0.016, 0.01),
);
/// The beak: where it starts, radius and length; each eye on the +x side.
const BEAK: (Vec3, f64, f64) = (Vec3::new(0.0, 0.33, 0.165), 0.011, 0.03);
/// See [`BEAK`].
const EYE: (Vec3, f64) = (Vec3::new(0.03, 0.345, 0.145), 0.006);
/// Each leg, from under the body to the ground, its radius, and the three toes' length.
const LEG: [Vec3; 2] = [Vec3::new(0.035, 0.12, 0.0), Vec3::new(0.035, 0.008, 0.01)];
/// See [`LEG`].
const LEG_RADIUS: f64 = 0.008;
/// See [`LEG`].
const TOE: f64 = 0.04;

/// A hen standing on y = 0 and facing +z, its feathers in the skin dye.
#[must_use]
pub(crate) fn hen(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();
  let feathers = Hung::on(0).dyed(Dye::Skin);
  let round = Shading::Round;
  let horn = Paint::new(YELLOW, Surface::Plain);
  let red = Paint::new(RED, Surface::Plain);

  for (at, size) in [BODY, BREAST, HEAD] {
    mesh.add(
      &egg(&detail, at, size, NEAR_CUTS - 1),
      &dyed_fur(),
      round,
      feathers,
    );
  }

  mesh.add(
    &limb(
      &detail,
      &[(NECK[0], NECK_RADIUS), (NECK[1], NECK_RADIUS * 0.8)],
      10,
    ),
    &dyed_fur(),
    round,
    feathers,
  );

  let ([height, root, edge], tail_at) = TAIL;

  mesh.add(
    &wing(height, root, edge, 0.04, 0.0, 0.01, 3).placed(
      &Frame::IDENTITY
        .turned_about(Vec3::Z, FRAC_PI_2)
        .turned_about(Vec3::X, -TAIL_LEAN)
        .moved(tail_at),
    ),
    &dyed_fur(),
    Shading::Soft,
    feathers,
  );
  mesh.add(
    &egg(&detail, COMB.0, COMB.1, NEAR_CUTS - 2),
    &red,
    round,
    Hung::on(0),
  );
  mesh.add(
    &cone(BEAK.1, BEAK.2, detail.sides(6)).placed(
      &Frame::IDENTITY
        .turned_about(Vec3::X, FRAC_PI_2)
        .moved(BEAK.0),
    ),
    &horn,
    Shading::Soft,
    Hung::on(0),
  );

  for side in [-1.0, 1.0] {
    let mirror = |at: Vec3| Vec3::new(at.x * side, at.y, at.z);

    mesh.add(
      &egg(&detail, mirror(WING.0), WING.1, NEAR_CUTS - 2),
      &dyed_fur(),
      round,
      feathers,
    );
    mesh.add(
      &egg(&detail, mirror(WATTLE.0), WATTLE.1, NEAR_CUTS - 2),
      &red,
      round,
      Hung::on(0),
    );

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
        Hung::on(0),
      );
    }

    let foot = mirror(LEG[1]);

    mesh.add(
      &limb(
        &detail,
        &[(mirror(LEG[0]), LEG_RADIUS), (foot, LEG_RADIUS)],
        6,
      ),
      &horn,
      round,
      Hung::on(0),
    );

    if detail.shows(LEG_RADIUS * 2.0) {
      for turn in [-0.5_f64, 0.0, 0.5] {
        mesh.add(
          &tilted_egg(
            &detail,
            foot + Vec3::new(turn.sin() * TOE * 0.5, 0.0, turn.cos() * TOE * 0.5),
            Vec3::new(LEG_RADIUS * 0.7, LEG_RADIUS * 0.5, TOE * 0.5),
            Vec3::Y,
            turn,
            NEAR_CUTS - 2,
          ),
          &horn,
          round,
          Hung::on(0),
        );
      }
    }
  }

  mesh
}
