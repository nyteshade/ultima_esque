//! A person's legs, boots, arms and hands, each half of a limb on its own bone.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::bevel_block;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, tilted_egg};
use super::parts::{ELBOWS, HIPS, KNEES, SHOULDERS, SIDES, dyed_cloth, leather, skin};

/// How far each leg is from the middle, in metres. Same value as the hips' `side * 0.1`
/// in character.js (`rules::character::Joint::pivot`).
const LEG_OUT: f64 = 0.1;

/// The thigh, hip to knee, as (height, forward, radius) in metres: full at the top,
/// narrowing to the knee 0.52 m up.
const THIGH: [(f64, f64, f64); 4] = [
  (0.975, 0.0, 0.086),
  (0.82, 0.006, 0.076),
  (0.6, 0.012, 0.059),
  (0.52, 0.012, 0.054),
];

/// The shin, knee to ankle: the calf swelling behind below the knee, the ankle 8 cm up.
const SHIN: [(f64, f64, f64); 4] = [
  (0.53, 0.012, 0.053),
  (0.41, -0.008, 0.06),
  (0.24, -0.002, 0.044),
  (0.12, 0.0, 0.037),
];

/// The boot's leg, from the calf to the ankle: (height, forward, radius).
const BOOT_LEG: [(f64, f64, f64); 2] = [(0.24, -0.002, 0.049), (0.07, 0.0, 0.051)];

/// The boot's foot: width, height and length in metres, its bevel, and where its middle
/// is (height and forward). It reaches from 7.5 cm behind the ankle to 19.5 cm before
/// it, as `BOOT_LENGTH` and `BOOT_FORWARD` in character.js place the browser's boot.
const FOOT: [f64; 4] = [0.104, 0.075, 0.27, 0.026];
/// See [`FOOT`].
const FOOT_AT: (f64, f64) = (0.0, 0.06);

/// The round of the toe: middle (height, forward) and half-size.
const TOE_AT: (f64, f64) = (0.04, 0.15);
/// See [`TOE_AT`].
const TOE: Vec3 = Vec3::new(0.05, 0.04, 0.055);

/// How far each arm is from the middle, in metres. Same value as `side * 0.25`.
const ARM_OUT: f64 = 0.25;

/// The sleeve over the upper arm, shoulder to elbow: (height, forward, radius).
const UPPER_ARM: [(f64, f64, f64); 3] =
  [(1.49, 0.0, 0.052), (1.33, 0.0, 0.048), (1.19, 0.0, 0.042)];

/// The elbow's round, where the two halves of the arm meet: height and radius.
const ELBOW: (f64, f64) = (1.18, 0.041);

/// The sleeve over the forearm, elbow to cuff.
const FOREARM: [(f64, f64, f64); 2] = [(1.18, 0.0, 0.041), (1.0, 0.004, 0.037)];

/// The bare wrist below the cuff.
const WRIST: [(f64, f64, f64); 2] = [(1.01, 0.004, 0.032), (0.9, 0.006, 0.028)];

/// The palm, the fingers curled under it and the thumb: middles (height, forward) and
/// half-sizes. The browser's hand is a ball of 5.5 cm 0.85 m up.
const PALM_AT: (f64, f64) = (0.858, 0.006);
/// See [`PALM_AT`].
const PALM: Vec3 = Vec3::new(0.021, 0.046, 0.038);
/// See [`PALM_AT`].
const FINGERS_AT: (f64, f64) = (0.8, 0.014);
/// See [`PALM_AT`].
const FINGERS: Vec3 = Vec3::new(0.019, 0.036, 0.033);
/// See [`PALM_AT`].
const THUMB_AT: (f64, f64, f64) = (0.012, 0.852, 0.036);
/// See [`PALM_AT`].
const THUMB: Vec3 = Vec3::new(0.012, 0.026, 0.012);
/// How far the thumb leans in toward the body, in radians.
const THUMB_LEAN: f64 = 0.4;

/// Sides round a leg up close.
const LEG_SIDES: usize = 16;

/// Sides round an arm up close.
const ARM_SIDES: usize = 14;

/// A limb's path at `x` metres to the side, from (height, forward, radius) stations.
fn path(x: f64, stations: &[(f64, f64, f64)]) -> Vec<(Vec3, f64)> {
  stations
    .iter()
    .map(|&(y, z, radius)| (Vec3::new(x, y, z), radius))
    .collect()
}

/// Both legs, with their boots, and both arms, with their hands.
pub(super) fn add_limbs(mesh: &mut LifeMesh, detail: &Detail) {
  let round = Shading::Round;

  for (index, side) in SIDES.into_iter().enumerate() {
    let (hip, knee) = (HIPS[index], KNEES[index]);
    let x = LEG_OUT * side;

    mesh.add(
      &limb(detail, &path(x, &THIGH), LEG_SIDES),
      &dyed_cloth(),
      round,
      Hung::on(hip).dyed(Dye::Hose),
    );
    mesh.add(
      &limb(detail, &path(x, &SHIN), LEG_SIDES),
      &dyed_cloth(),
      round,
      Hung::on(knee).dyed(Dye::Hose),
    );
    mesh.add(
      &limb(detail, &path(x, &BOOT_LEG), LEG_SIDES),
      &leather(),
      round,
      Hung::on(knee),
    );

    let [width, height, length, bevel] = FOOT;

    mesh.add(
      &bevel_block(width, height, length, bevel).moved(Vec3::new(x, FOOT_AT.0, FOOT_AT.1)),
      &leather(),
      Shading::Soft,
      Hung::on(knee),
    );
    mesh.add(
      &egg(detail, Vec3::new(x, TOE_AT.0, TOE_AT.1), TOE, NEAR_CUTS - 1),
      &leather(),
      round,
      Hung::on(knee),
    );

    add_arm(mesh, detail, index, side);
  }
}

/// One arm: the sleeve on the shoulder's bone, the forearm, wrist and hand on the
/// elbow's.
fn add_arm(mesh: &mut LifeMesh, detail: &Detail, index: usize, side: f64) {
  let (shoulder, elbow) = (SHOULDERS[index], ELBOWS[index]);
  let x = ARM_OUT * side;
  let round = Shading::Round;
  let skin_hung = Hung::on(elbow).dyed(Dye::Skin);

  mesh.add(
    &limb(detail, &path(x, &UPPER_ARM), ARM_SIDES),
    &dyed_cloth(),
    round,
    Hung::on(shoulder).dyed(Dye::Tunic),
  );
  mesh.add(
    &egg(
      detail,
      Vec3::new(x, ELBOW.0, 0.0),
      Vec3::new(ELBOW.1, ELBOW.1, ELBOW.1),
      NEAR_CUTS - 1,
    ),
    &dyed_cloth(),
    round,
    Hung::on(elbow).dyed(Dye::Tunic),
  );
  mesh.add(
    &limb(detail, &path(x, &FOREARM), ARM_SIDES),
    &dyed_cloth(),
    round,
    Hung::on(elbow).dyed(Dye::Tunic),
  );
  mesh.add(
    &limb(detail, &path(x, &WRIST), ARM_SIDES),
    &skin(),
    round,
    skin_hung,
  );
  mesh.add(
    &egg(
      detail,
      Vec3::new(x, PALM_AT.0, PALM_AT.1),
      PALM,
      NEAR_CUTS - 1,
    ),
    &skin(),
    round,
    skin_hung,
  );

  if detail.shows(FINGERS.x) {
    mesh.add(
      &egg(
        detail,
        Vec3::new(x, FINGERS_AT.0, FINGERS_AT.1),
        FINGERS,
        NEAR_CUTS - 1,
      ),
      &skin(),
      round,
      skin_hung,
    );
    mesh.add(
      &tilted_egg(
        detail,
        Vec3::new(x - THUMB_AT.0 * side, THUMB_AT.1, THUMB_AT.2),
        THUMB,
        Vec3::Z,
        THUMB_LEAN * side,
        NEAR_CUTS - 2,
      ),
      &skin(),
      round,
      skin_hung,
    );
  }
}
