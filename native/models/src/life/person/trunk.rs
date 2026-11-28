//! A person's tunic: a shell over the body from the shoulders to mid-thigh, belted at the
//! waist, loose below the belt and hanging in soft vertical folds. The belt and its buckle,
//! and the neck, are here too.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg};
use super::body::{hip_on, hip_share, trunk_at};
use super::loft::{folded_ring, loft, ring};
use super::parts::{BODY, dyed_cloth, iron, leather};

/// How far the tunic stands off the body above the belt, in metres: 1.5 cm, enough for the
/// cloth to clear the skin without looking padded.
const ABOVE_BELT: f64 = 0.015;

/// How far it stands off at the hem, in metres: 3 cm, so the thighs swing inside it.
const AT_HEM: f64 = 0.030;

/// How deep the folds below the belt are, in metres: 1.5 cm.
const FOLD: f64 = 0.015;

/// How many folds go round the tunic below the belt.
const FOLDS: usize = 9;

/// Where the tunic's hem is, in metres above the soles: mid-thigh.
const HEM_AT: f64 = 0.72;

/// Where the belt is, in metres above the soles: the narrowest part of the waist.
const BELT_AT: f64 = 1.02;

/// How tall the belt is, in metres.
const BELT_HEIGHT: f64 = 0.048;

/// How far the belt stands off the tunic, in metres.
const BELT_OUT: f64 = 0.008;

/// The buckle at the front of the belt: middle and half-size in metres.
const BUCKLE_AT: Vec3 = Vec3::new(0.0, 1.02, 0.128);
/// See [`BUCKLE_AT`].
const BUCKLE: Vec3 = Vec3::new(0.022, 0.02, 0.008);

/// Sides round the tunic up close.
const TUNIC_SIDES: usize = 32;

/// Rings from the hem up to the collar, in metres: closer together where the shape changes
/// most, so the folds and the waist read smoothly.
const RINGS: [f64; 17] = [
  0.72, 0.78, 0.84, 0.90, 0.96, 1.00, 1.02, 1.06, 1.12, 1.20, 1.30, 1.40, 1.46, 1.48, 1.50, 1.525,
  1.545,
];

/// How far the tunic stands off the body at `y` metres up, in metres: tight above the belt,
/// loosening below it.
fn offset_at(y: f64) -> f64 {
  if y >= BELT_AT {
    ABOVE_BELT
  } else {
    let down = (BELT_AT - y) / (BELT_AT - HEM_AT);

    ABOVE_BELT + (AT_HEM - ABOVE_BELT) * down
  }
}

/// The tunic, the belt and its buckle.
pub(super) fn add_trunk(mesh: &mut LifeMesh, detail: &Detail) {
  let sides = detail.sides(TUNIC_SIDES);
  let rings: Vec<Vec<Vec3>> = RINGS
    .iter()
    .map(|&y| {
      let (across, depth) = trunk_at(y);
      let out = offset_at(y);
      let at = Vec3::new(0.0, y, 0.0);

      if y < BELT_AT {
        // Below the belt the cloth hangs in folds, deeper toward the hem.
        let down = (BELT_AT - y) / (BELT_AT - HEM_AT);

        folded_ring(at, across + out, depth + out, sides, FOLDS, FOLD * down)
      } else {
        ring(at, across + out, depth + out, sides)
      }
    })
    .collect();

  // The hem follows the thighs by the same rule the body's own skin does, so that a sitter's
  // tunic goes with the legs instead of standing off them.
  mesh.add_by(&loft(&rings, false), &dyed_cloth(), Shading::Round, |at| {
    Hung::on(BODY)
      .with_blend(hip_on(at.x), hip_share(at.y))
      .dyed(Dye::Tunic)
  });

  add_belt(mesh, detail);
}

/// The belt round the waist, and its buckle at the front.
fn add_belt(mesh: &mut LifeMesh, detail: &Detail) {
  let sides = detail.sides(TUNIC_SIDES);
  let (across, depth) = trunk_at(BELT_AT);
  let out = offset_at(BELT_AT) + BELT_OUT;
  let rings: Vec<Vec<Vec3>> = [BELT_AT - BELT_HEIGHT / 2.0, BELT_AT + BELT_HEIGHT / 2.0]
    .iter()
    .map(|&y| ring(Vec3::new(0.0, y, 0.0), across + out, depth + out, sides))
    .collect();

  mesh.add(
    &loft(&rings, false),
    &leather(),
    Shading::Soft,
    Hung::on(BODY),
  );

  if detail.shows(BUCKLE.x * 2.0) {
    mesh.add(
      &egg(detail, BUCKLE_AT, BUCKLE, NEAR_CUTS - 2),
      &iron(),
      Shading::Soft,
      Hung::on(BODY),
    );
  }
}
