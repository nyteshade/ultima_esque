//! A harness on its stand: a helm, a breastplate and a skirt of mail on a wooden cross.

use crate::math::Vec3;

use super::super::extent::Extent;
use super::super::form::Ring;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, steel};

/// Width of the stand's foot and of the harness's shoulders, in metres.
const WIDTH: f64 = 0.6;

/// Depth of the stand's foot, in metres.
const DEPTH: f64 = 0.5;

/// Height of the stand to the crown of the helm, in metres: a man of 1.75 m.
const HEIGHT: f64 = 1.76;

/// Side of the stand's post and of the two crossed feet, in metres.
const POST: f64 = 0.07;

/// Height of the arm that carries the shoulders, in metres: 1.42, a man's shoulder.
const SHOULDER: f64 = 1.42;

/// The cuirass as cross-sections from the waist up, each (height above the floor,
/// half-width, half-depth), in metres: a waist of 0.34 m, a chest of 0.44 m and a
/// neck opening, the proportions of a breastplate of about 1450.
const CUIRASS: [(f64, f64, f64); 5] = [
  (0.98, 0.17, 0.125),
  (1.12, 0.2, 0.15),
  (1.28, 0.22, 0.155),
  (1.4, 0.2, 0.12),
  (1.47, 0.08, 0.075),
];

/// The skirt of mail below the waist, as the same cross-sections, flaring to the hips.
const SKIRT: [(f64, f64, f64); 3] = [(0.68, 0.22, 0.17), (0.85, 0.2, 0.15), (0.98, 0.165, 0.12)];

/// Sides of the harness's cross-sections up close.
const SIDES: usize = 18;

/// Radius of the helm, in metres: a head of 0.19 m and its padding.
const HELM: f64 = 0.115;

/// The helm's outline, each (share of its radius, share of its height): the flared
/// tail, the skull and the point of a sallet or bascinet.
const HELM_OUTLINE: [(f64, f64); 7] = [
  (1.05, 0.0),
  (1.0, 0.1),
  (1.0, 0.45),
  (0.85, 0.7),
  (0.55, 0.9),
  (0.2, 0.98),
  (0.0, 1.0),
];

/// Height of the helm, in metres.
const HELM_HEIGHT: f64 = 0.27;

/// A pauldron on each shoulder: its radius, in metres.
const PAULDRON: f64 = 0.09;

/// How much brighter than black ironwork mail is: dull rings, far darker than plate.
const MAIL_TONE: f64 = 1.8;

/// The room an armour stand takes.
pub(in crate::furniture) fn armour_stand_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT)
}

/// A harness on a stand, facing south: a post on crossed feet with an arm at the
/// shoulders, carrying a skirt of mail, a cuirass with a pauldron on each shoulder,
/// and a helm on the post's head.
pub(in crate::furniture) fn armour_stand(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(
      &steel(),
      [CUIRASS[2].1 * 2.0, HEIGHT, CUIRASS[2].2 * 2.0],
      Vec3::ZERO,
    );

    return;
  }

  kit.worn(&dark_wood(), [WIDTH, POST, POST], Vec3::ZERO);
  kit.worn(&dark_wood(), [POST, POST, DEPTH], Vec3::ZERO);
  kit.worn(
    &dark_wood(),
    [POST, HEIGHT - HELM_HEIGHT, POST],
    Vec3::Y * POST,
  );
  kit.worn(
    &dark_wood(),
    [WIDTH - PAULDRON, POST, POST],
    Vec3::Y * (SHOULDER - POST),
  );

  let rings = |sections: &[(f64, f64, f64)]| -> Vec<Ring> {
    sections
      .iter()
      .map(|&(height, half_width, half_depth)| Ring {
        center: Vec3::Y * height,
        across: Vec3::X * half_width,
        up: Vec3::Z * half_depth,
      })
      .collect()
  };

  kit.body(&iron().toned(MAIL_TONE), &rings(&SKIRT), SIDES);
  kit.body(&steel(), &rings(&CUIRASS), SIDES);

  for side in [-1.0, 1.0] {
    let at = Vec3::new(
      side * (WIDTH / 2.0 - PAULDRON),
      SHOULDER - PAULDRON / 2.0,
      0.0,
    );

    kit.turned(
      &steel(),
      &[
        (PAULDRON, 0.0),
        (PAULDRON * PAULDRON_DOME.0, PAULDRON * PAULDRON_DOME.1),
        (0.0, PAULDRON * PAULDRON_DOME.2),
      ],
      SIDES,
      at,
    );
  }

  kit.spindle(
    &steel(),
    &HELM_OUTLINE,
    (HELM, HELM_HEIGHT),
    SIDES,
    Vec3::Y * (HEIGHT - HELM_HEIGHT),
  );
}

/// The dome of a pauldron: the share of its radius at its shoulder, the height of the
/// shoulder and the height of its crown, in radii.
const PAULDRON_DOME: (f64, f64, f64) = (0.75, 0.5, 0.75);
