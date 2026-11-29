//! A person's tunic: a shell over the body from the shoulders to mid-thigh, belted at the
//! waist, loose below the belt and hanging in soft vertical folds. The belt and its buckle,
//! and the neck, are here too.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg};
use super::body::{hip_on, hip_share, trunk_at};
use super::loft::{fewest, folded_ring, loft, ring};
use super::outline::{SHOULDER, outline_at, shoulder_line};
use super::parts::{BODY, dyed_cloth, iron, leather};

/// How far the tunic stands off the body above the belt, in metres: 1.5 cm, enough for the
/// cloth to clear the skin without looking padded.
const ABOVE_BELT: f64 = 0.015;

/// How far the tunic's top edge is tucked below the cloak's own top edge, in metres: 1 cm,
/// so that a figure swaying about its z axis cannot lift the tunic's edge, which is the
/// nearer the middle, above the cloak's and show a patch of it at the shoulder blade.
const UNDER_CLOAK: f64 = 0.010;

/// How far it stands off at the hem, in metres: 3 cm, so the thighs swing inside it.
const AT_HEM: f64 = 0.030;

/// How deep the folds below the belt are, in metres: 1.2 cm, within the 1 to 3 cm a
/// tunic's folds run to. A fold this shallow on a body this round has crests and valleys
/// that turn by less than 45 degrees, so the cloth shades as one smooth surface.
const FOLD: f64 = 0.012;

/// How many folds go round the tunic below the belt: six, which is what a tunic gathered
/// at a belt hangs in.
const FOLDS: usize = 6;

/// How many sides one fold is cut into, so that its crest and its valley are both round
/// rather than a ridge and a groove.
const SIDES_PER_FOLD: usize = 7;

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

/// Sides round the tunic up close: enough that each of [`FOLDS`] folds is cut into
/// [`SIDES_PER_FOLD`] sides, so the folds read as cloth and not as a cog.
const TUNIC_SIDES: usize = FOLDS * SIDES_PER_FOLD;

/// Rings from the hem up to where the shoulder begins, in metres: closer together where the
/// shape changes most, so the folds and the waist read smoothly.
const RINGS: [f64; 14] = [
  0.72, 0.78, 0.84, 0.90, 0.96, 1.00, 1.02, 1.06, 1.12, 1.20, 1.30, 1.38, 1.43, 1.46,
];

/// How deep the tunic's folds are at `y` metres up, in metres: none at the belt, where the
/// cloth is gathered, and [`FOLD`] at the hem.
fn fold_at(y: f64) -> f64 {
  if y >= BELT_AT {
    return 0.0;
  }
  let down = (BELT_AT - y) / (BELT_AT - HEM_AT);

  FOLD * down * down
}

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
  let mut rings: Vec<Vec<Vec3>> = fewest(&RINGS, detail.bands(RINGS.len()))
    .into_iter()
    .map(|y| {
      let (across, depth) = trunk_at(y);
      let out = offset_at(y);
      let at = Vec3::new(0.0, y, 0.0);

      // Above the belt the cloth follows the body's own outline, so that it rounds over
      // the shoulder instead of standing off it as a box. Below it, it hangs in folds.
      let reach = if y >= BELT_AT { outline_at(y) } else { across };

      // The folds fade out at the belt, where the cloth is gathered, so that the cloth
      // above and below it is one smooth surface.
      folded_ring(at, reach + out, depth + out, sides, FOLDS, fold_at(y))
    })
    .collect();

  // The top edge is not a level ring: it falls from the throat to the shoulder point and
  // runs level from there round the back, so the tunic hangs off the shoulder's round. It
  // is tucked [`UNDER_CLOAK`] below the cloak's own top edge, which follows the same line
  // at a wider reach: the two are one curve in x and y, so a figure that sways about z
  // would otherwise lift the tunic's edge, which is the nearer the middle, above the
  // cloak's and show a patch of tunic at the shoulder blade.
  rings.push(
    (0..sides)
      .map(|step| {
        let angle = std::f64::consts::TAU * real(step) / real(sides);
        let reach = outline_at(SHOULDER) + offset_at(SHOULDER);
        let x = reach * angle.cos();
        let y = shoulder_line(x) - UNDER_CLOAK;
        let (_, depth) = trunk_at(y);
        let out = offset_at(y);

        Vec3::new(x, y, (depth + out) * angle.sin())
      })
      .collect(),
  );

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
