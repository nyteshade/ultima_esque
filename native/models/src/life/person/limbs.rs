//! A person's legs and arms as cloth over the body: hose and boots over each leg, and a
//! sleeve down each arm to the wrist, loose, with a fold at the elbow. The hands hang on
//! the elbows (`hand.rs`).

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::share_byte;
use crate::shape::bevel_block;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg};
use super::hand::add_hands;
use super::loft::{folded_ring, loft, ring};
use super::parts::{BODY, ELBOWS, HIPS, KNEES, SHOULDERS, SIDES, dyed_cloth, leather};

/// How far each leg is from the middle, in metres: the hips' own `side * 0.1`.
const LEG_OUT: f64 = 0.1;

/// How far the hose stands off the leg, in metres.
const HOSE_OUT: f64 = 0.008;

/// The hose as (height, radius, forward) in metres, from the top of the thigh down to where
/// the boot takes over.
const HOSE: [(f64, f64, f64); 9] = [
  (0.980, 0.090, 0.0),
  (0.900, 0.086, 0.002),
  (0.800, 0.078, 0.004),
  (0.700, 0.068, 0.006),
  (0.600, 0.058, 0.008),
  (0.520, 0.052, 0.008),
  (0.460, 0.050, 0.004),
  (0.373, 0.060, -0.006),
  (0.240, 0.048, -0.002),
];

/// The boot's leg, from the calf down to the ankle: (height, radius, forward).
const BOOT_LEG: [(f64, f64, f64); 3] = [
  (0.260, 0.052, -0.002),
  (0.160, 0.046, 0.0),
  (0.070, 0.044, 0.0),
];

/// The boot's foot: width, height and length in metres, its bevel, and where its middle is
/// (height and forward). It reaches from 7.5 cm behind the ankle to 19.5 cm before it, as
/// `BOOT_LENGTH` and `BOOT_FORWARD` in character.js place the browser's boot.
const FOOT: [f64; 4] = [0.104, 0.075, 0.27, 0.026];
/// See [`FOOT`].
const FOOT_AT: (f64, f64) = (0.0, 0.06);

/// The round of the toe: middle (height, forward) and half-size.
const TOE_AT: (f64, f64) = (0.04, 0.15);
/// See [`TOE_AT`].
const TOE: Vec3 = Vec3::new(0.05, 0.04, 0.055);

/// How far each arm hangs from the middle, in metres: the shoulders' own `side * 0.25`.
const ARM_OUT: f64 = 0.25;

/// How far the sleeve stands off the arm, in metres: 1.5 cm, a little loose.
const SLEEVE_OUT: f64 = 0.015;

/// The sleeve as (height, radius, across-shift) in metres, from the top of the shoulder down
/// to the cuff at the wrist. It follows the arm's own taper, a little wider.
const SLEEVE: [(f64, f64, f64); 10] = [
  (1.530, 0.072, -0.035),
  (1.480, 0.064, -0.025),
  (1.420, 0.052, -0.005),
  (1.340, 0.047, 0.0),
  (1.260, 0.043, 0.0),
  (1.180, 0.042, 0.0),
  (1.100, 0.043, 0.0),
  (1.000, 0.036, 0.0),
  (0.940, 0.031, 0.0),
  (0.880, 0.028, 0.0),
];

/// How deep the fold at the elbow is, in metres.
const ELBOW_FOLD: f64 = 0.008;

/// How many folds go round the sleeve at the elbow.
const SLEEVE_FOLDS: usize = 5;

/// Sides round a leg up close.
const LEG_SIDES: usize = 20;

/// Sides round an arm up close.
const ARM_SIDES: usize = 18;

/// How far above and below a joint the cloth blends from one bone to the next, in metres.
const BLEND: f64 = 0.08;

/// How much of a corner follows the second bone, 0–255, for a corner `y` metres up when the
/// blend runs from `from` (all the first bone) to `to` (all the second).
fn blend(y: f64, from: f64, to: f64) -> u8 {
  let share = ((y - from) / (to - from)).clamp(0.0, 1.0);

  // A smooth step, so the cloth has no crease where the blend begins or ends.
  share_byte(share * share * (3.0 - 2.0 * share))
}

/// Both legs in hose and boots, and both sleeves, then the hands.
pub(super) fn add_limbs(mesh: &mut LifeMesh, detail: &Detail) {
  for (index, side) in SIDES.into_iter().enumerate() {
    add_leg(mesh, detail, index, side);
    add_sleeve(mesh, detail, index, side);
  }

  add_hands(mesh, detail);
}

/// One leg in hose and a boot, blended over the hip and the knee as the body is.
fn add_leg(mesh: &mut LifeMesh, detail: &Detail, index: usize, side: f64) {
  let (hip, knee) = (HIPS[index], KNEES[index]);
  let sides = detail.sides(LEG_SIDES);
  let rings: Vec<Vec<Vec3>> = HOSE
    .iter()
    .map(|&(y, radius, forward)| {
      ring(
        Vec3::new(LEG_OUT * side, y, forward),
        radius + HOSE_OUT,
        (radius + HOSE_OUT) * LEG_DEPTH,
        sides,
      )
    })
    .collect();

  mesh.add_by(&loft(&rings, false), &dyed_cloth(), Shading::Round, |at| {
    let to_hip = blend(at.y, 0.96 + BLEND / 2.0, 0.96 - BLEND / 2.0);
    let to_knee = blend(at.y, 0.52 + BLEND / 2.0, 0.52 - BLEND / 2.0);

    if to_knee > 0 {
      Hung::on(knee)
        .with_blend(hip, 255 - to_knee)
        .dyed(Dye::Hose)
    } else {
      Hung::on(hip).with_blend(BODY, 255 - to_hip).dyed(Dye::Hose)
    }
  });

  let boot_rings: Vec<Vec<Vec3>> = BOOT_LEG
    .iter()
    .map(|&(y, radius, forward)| {
      ring(
        Vec3::new(LEG_OUT * side, y, forward),
        radius,
        radius * LEG_DEPTH,
        sides,
      )
    })
    .collect();

  mesh.add(
    &loft(&boot_rings, false),
    &leather(),
    Shading::Round,
    Hung::on(knee),
  );

  let [width, height, length, bevel] = FOOT;

  mesh.add(
    &bevel_block(width, height, length, bevel).moved(Vec3::new(
      LEG_OUT * side,
      FOOT_AT.0,
      FOOT_AT.1,
    )),
    &leather(),
    Shading::Soft,
    Hung::on(knee),
  );
  mesh.add(
    &egg(
      detail,
      Vec3::new(LEG_OUT * side, TOE_AT.0, TOE_AT.1),
      TOE,
      NEAR_CUTS - 1,
    ),
    &leather(),
    Shading::Round,
    Hung::on(knee),
  );
}

/// How much deeper a leg is front to back than it is across.
const LEG_DEPTH: f64 = 1.06;

/// One sleeve, from the shoulder down to the cuff, with a fold at the elbow.
fn add_sleeve(mesh: &mut LifeMesh, detail: &Detail, index: usize, side: f64) {
  let (shoulder, elbow) = (SHOULDERS[index], ELBOWS[index]);
  let sides = detail.sides(ARM_SIDES);
  let rings: Vec<Vec<Vec3>> = SLEEVE
    .iter()
    .map(|&(y, radius, shift)| {
      let at = Vec3::new((ARM_OUT + shift) * side, y, 0.0);
      let out = radius + SLEEVE_OUT;
      // A fold or two at the elbow, where the cloth gathers.
      let near_elbow = 1.0 - ((y - 1.18) / 0.12).abs().clamp(0.0, 1.0);

      if near_elbow > 0.0 {
        folded_ring(at, out, out, sides, SLEEVE_FOLDS, ELBOW_FOLD * near_elbow)
      } else {
        ring(at, out, out, sides)
      }
    })
    .collect();

  mesh.add_by(&loft(&rings, false), &dyed_cloth(), Shading::Round, |at| {
    let to_shoulder = blend(at.y, 1.48 + BLEND / 2.0, 1.48 - BLEND / 2.0);
    let to_elbow = blend(at.y, 1.18 + BLEND / 2.0, 1.18 - BLEND / 2.0);

    if to_elbow > 0 {
      Hung::on(elbow)
        .with_blend(shoulder, 255 - to_elbow)
        .dyed(Dye::Tunic)
    } else {
      Hung::on(shoulder)
        .with_blend(BODY, 255 - to_shoulder)
        .dyed(Dye::Tunic)
    }
  });
}
