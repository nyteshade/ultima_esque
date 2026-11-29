//! A person's body as one skin: the trunk and neck, the two legs and the two arms, each
//! lofted from rings of points round its bone, and blended between two bones where a limb
//! meets the body or bends at a joint.
//!
//! The figures are real adult ones. A man's shoulders are about two head-heights across,
//! his chest 35 cm across and 23 cm deep, his waist narrower and his hips 35 cm; a woman's
//! hips are wider and her shoulders a little narrower. One mesh serves every person, so
//! the shared build below sits between the two.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::share_byte;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::loft::{loft, profile_at, profile_stations, ring, stations};
use super::parts::{BODY, ELBOWS, HIPS, KNEES, SHOULDERS, SIDES, skin};

/// A grown man's head from chin to crown, in metres. Same value as `MAN_HEIGHT` in
/// `head_measure.rs`, which the head is built to.
pub const MAN_HEAD: f64 = 0.226;
/// A grown woman's head from chin to crown, in metres. Same value as `WOMAN_HEIGHT` in
/// `head_measure.rs`.
pub const WOMAN_HEAD: f64 = 0.224;
/// Where the chin is above the soles, in metres. Same value as `CHIN_ABOVE_SOLES` in
/// `head_measure.rs`: the head is not this file's to move, so the body is built to it.
pub const CHIN: f64 = 1.585;
/// A grown man's height from the soles to the crown, in metres: the chin plus his head,
/// which is 7.5 heads.
pub const MAN_HEIGHT: f64 = CHIN + MAN_HEAD;
/// A grown woman's height from the soles to the crown, in metres: the chin plus her head,
/// which is 7.5 heads.
pub const WOMAN_HEIGHT: f64 = CHIN + WOMAN_HEAD;
/// A grown man's shoulders across the deltoids, in metres: two head-heights.
pub const MAN_SHOULDERS: f64 = 2.0 * MAN_HEAD;
/// A grown woman's shoulders across the deltoids, in metres: a little less than two heads.
pub const WOMAN_SHOULDERS: f64 = 1.87 * WOMAN_HEAD;
/// A grown man's chest across, in metres. Adult chests measure 30 to 36 cm.
pub const MAN_CHEST: f64 = 0.350;
/// A grown woman's chest across, in metres.
pub const WOMAN_CHEST: f64 = 0.330;
/// A grown man's chest front to back, in metres. Adult chests measure 20 to 25 cm deep.
pub const MAN_CHEST_DEPTH: f64 = 0.230;
/// A grown woman's chest front to back, in metres.
pub const WOMAN_CHEST_DEPTH: f64 = 0.215;
/// A grown man's waist across, in metres: narrower than his chest.
pub const MAN_WAIST: f64 = 0.290;
/// A grown woman's waist across, in metres.
pub const WOMAN_WAIST: f64 = 0.260;
/// A grown man's hips across, in metres. Adult hips measure 32 to 38 cm.
pub const MAN_HIPS: f64 = 0.350;
/// A grown woman's hips across, in metres: wider than a man's.
pub const WOMAN_HIPS: f64 = 0.375;
/// A grown neck across, in metres. Adult necks measure 11 to 13 cm.
pub const NECK: f64 = 0.120;

/// The shared build's chest across, in metres: between a man's and a woman's, since one
/// mesh serves every person.
const CHEST: f64 = (MAN_CHEST + WOMAN_CHEST) / 2.0;
/// The shared build's chest front to back, in metres.
const CHEST_DEPTH: f64 = (MAN_CHEST_DEPTH + WOMAN_CHEST_DEPTH) / 2.0;
/// The shared build's waist across, in metres.
const WAIST: f64 = (MAN_WAIST + WOMAN_WAIST) / 2.0;
/// The shared build's hips across, in metres.
const HIPS_ACROSS: f64 = (MAN_HIPS + WOMAN_HIPS) / 2.0;
/// The shared build's shoulders across the deltoids, in metres.
const SHOULDERS_ACROSS: f64 = (MAN_SHOULDERS + WOMAN_SHOULDERS) / 2.0;

/// How far out the trunk's own shoulder point is, in metres: the top of the trapezius,
/// where the arm's deltoid takes over. A man's shoulders are [`MAN_SHOULDERS`] across the
/// deltoids, and the trunk is a little inside that.
const SHOULDER_HALF: f64 = SHOULDERS_ACROSS / 2.0 * 0.72;

/// Where the trunk's shoulder point is, in metres above the soles: the height at which the
/// trapezius has fallen from the neck's base to [`SHOULDER_HALF`]. It is set so that the
/// line from the neck's base (1.545 m, [`NECK`] wide) out to the deltoid's outer point
/// falls at about 20 degrees below horizontal, which is how a real adult's shoulder slopes.
const SHOULDER_AT: f64 = 1.505;

/// The trunk and neck as (height, half-width across, half-depth front to back) in metres,
/// from the crotch up to where the neck goes into the skull. The shared build: a chest
/// [`CHEST`] across and [`CHEST_DEPTH`] deep, a waist [`WAIST`], hips [`HIPS_ACROSS`], and
/// the trapezius falling from the neck to the shoulders at about 17 degrees.
pub(super) const TRUNK: [(f64, f64, f64); 13] = [
  (0.84, HIPS_ACROSS / 2.0 * 0.86, 0.100),
  (0.90, HIPS_ACROSS / 2.0 * 0.96, 0.110),
  (0.96, HIPS_ACROSS / 2.0, 0.115),
  (1.02, WAIST / 2.0 * 1.10, 0.105),
  (1.08, WAIST / 2.0, 0.098),
  (1.16, CHEST / 2.0 * 0.90, 0.104),
  (1.24, CHEST / 2.0 * 0.97, 0.112),
  (1.32, CHEST / 2.0, CHEST_DEPTH / 2.0),
  (1.40, CHEST / 2.0 * 0.97, 0.108),
  (1.46, SHOULDER_HALF, 0.098),
  (SHOULDER_AT, SHOULDER_HALF, 0.095),
  (1.525, SHOULDER_HALF * 0.84, 0.085),
  (1.545, NECK / 2.0 * 1.25, 0.065),
];

/// The neck's own rings above the trunk: (height, half-width, half-depth). It is [`NECK`]
/// across and sits under the back of the skull.
pub(super) const NECK_RINGS: [(f64, f64, f64); 2] = [
  (1.560, NECK / 2.0, 0.058),
  (1.600, NECK / 2.0 * 0.97, 0.056),
];

/// Where the hips' hinges are, in metres above the soles: the same as `HIP_HEIGHT` in
/// `rules::character`, which the figure's own bones are placed at.
const HIP_AT: f64 = 0.96;

/// How far above and below the hip the trunk's own skin blends onto the thigh, in metres:
/// wider than [`BLEND`], because the crotch is a broad hinge and a sitter's seat must go
/// with the thighs rather than stay behind.
const HIP_BLEND: f64 = 0.12;

/// How far each leg is from the middle, in metres: the hips' own `side * 0.1`.
const LEG_OUT: f64 = 0.1;

/// A leg as (height, radius, forward) in metres, from inside the hip down to the ankle:
/// a thigh 8.8 cm thick at the top, a knee, a calf widest a third of the way down the shin,
/// and an ankle 3.4 cm.
const LEG: [(f64, f64, f64); 12] = [
  (0.990, 0.078, 0.0),
  (0.960, 0.080, 0.0),
  (0.900, 0.082, 0.002),
  (0.800, 0.078, 0.004),
  (0.700, 0.068, 0.006),
  (0.600, 0.058, 0.008),
  (0.520, 0.052, 0.008),
  (0.460, 0.050, 0.004),
  (0.373, 0.060, -0.006),
  (0.280, 0.050, -0.002),
  (0.180, 0.040, 0.0),
  (0.080, 0.034, 0.0),
];

/// How far each arm hangs from the middle, in metres: the shoulders' own `side * 0.25`.
pub(super) const ARM_OUT: f64 = 0.25;

/// An arm as (height, radius, across-shift) in metres, from the top of the deltoid down to
/// the wrist. The shoulder's pivot is 25 cm from the middle, which is where the elbow and
/// the hand hang; the deltoid is set inboard of it so that the shoulders read as
/// [`SHOULDERS_ACROSS`] across, and the upper arm drifts out to the pivot by the elbow. The
/// forearm swells a little below the elbow and the wrist is 2.6 cm.
pub(super) const ARM: [(f64, f64, f64); 17] = [
  (1.545, 0.022, -0.190),
  (1.535, 0.030, -0.170),
  (1.525, 0.040, -0.145),
  (1.515, 0.050, -0.115),
  (1.505, 0.058, -0.099),
  (1.495, 0.064, -0.084),
  (1.485, 0.064, -0.084),
  (1.470, 0.060, -0.086),
  (1.440, 0.048, -0.080),
  (1.420, 0.042, -0.078),
  (1.340, 0.045, -0.012),
  (1.260, 0.041, 0.0),
  (1.180, 0.039, 0.0),
  (1.100, 0.041, 0.0),
  (1.000, 0.034, 0.0),
  (0.940, 0.029, 0.0),
  (0.880, 0.026, 0.0),
];

/// How far above and below a joint the skin blends from one bone to the next, in metres:
/// 8 cm, so the surface bends over the joint instead of creasing at it.
const BLEND: f64 = 0.08;

/// Sides round the trunk up close: enough that its outline reads as smooth at a pace.
const TRUNK_SIDES: usize = 32;

/// Rings up the trunk up close: enough that the waist and the chest read as curves.
pub(super) const TRUNK_RINGS: usize = 14;

/// The fewest rings a trunk is built with, however far off it is drawn: below this the
/// waist and the chest are one straight cone, and the figure stops looking like a person.
pub(super) const FEWEST_TRUNK_RINGS: usize = 6;

/// The fewest rings a limb is built with, however far off it is drawn: enough for the knee
/// and the elbow to bend at.
const FEWEST_LIMB_RINGS: usize = 4;

/// Sides round a leg up close.
const LEG_SIDES: usize = 20;

/// Rings down a leg up close: enough for the knee and the calf to read.
const LEG_RINGS: usize = 12;

/// Sides round an arm up close.
const ARM_SIDES: usize = 18;

/// Rings down an arm up close: enough for the deltoid and the elbow to read.
const ARM_RINGS: usize = 10;

/// How much of a corner follows the second bone, 0–255, for a corner `y` metres up when the
/// blend runs from `from` (all the first bone) to `to` (all the second).
fn blend(y: f64, from: f64, to: f64) -> u8 {
  let share = ((y - from) / (to - from)).clamp(0.0, 1.0);

  // A smooth step, so the surface has no crease where the blend begins or ends.
  share_byte(share * share * (3.0 - 2.0 * share))
}

/// The body: the trunk and neck, both legs and both arms, as one skin in the skin dye.
pub(super) fn add_body(mesh: &mut LifeMesh, detail: &Detail) {
  let round = Shading::Round;
  let bare = skin();
  let skin_dye = Dye::Skin;

  // The trunk and neck, all on the body's own bone.
  let sides = detail.sides(TRUNK_SIDES);
  let mut rings: Vec<Vec<Vec3>> =
    stations(&TRUNK, detail.bands(TRUNK_RINGS).max(FEWEST_TRUNK_RINGS))
      .into_iter()
      .map(|(y, across, depth)| ring(Vec3::new(0.0, y, 0.0), across, depth, sides))
      .collect();

  for &(y, across, depth) in &NECK_RINGS {
    rings.push(ring(Vec3::new(0.0, y, 0.0), across, depth, sides));
  }

  // The crotch is between the hips, not on the body's own bone: the lowest rings follow the
  // hip on their own side, so a sitter's seat goes with the thighs.
  mesh.add_by(&loft(&rings, true), &bare, round, |at| {
    Hung::on(BODY)
      .with_blend(hip_on(at.x), hip_share(at.y))
      .dyed(skin_dye)
  });

  for (index, side) in SIDES.into_iter().enumerate() {
    add_leg(mesh, detail, index, side);
    add_arm(mesh, detail, index, side);
  }
}

/// One leg, from inside the hip down to the ankle: the body's bone above the hip, the hip's
/// bone down the thigh, and the knee's bone down the shin, blended over [`BLEND`] at each.
fn add_leg(mesh: &mut LifeMesh, detail: &Detail, index: usize, side: f64) {
  let (hip, knee) = (HIPS[index], KNEES[index]);
  let sides = detail.sides(LEG_SIDES);
  let rings: Vec<Vec<Vec3>> = stations(&LEG, detail.bands(LEG_RINGS).max(FEWEST_LIMB_RINGS))
    .into_iter()
    .map(|(y, radius, forward)| {
      ring(
        Vec3::new(LEG_OUT * side, y, forward),
        radius,
        radius * LEG_DEPTH,
        sides,
      )
    })
    .collect();
  let shape = loft(&rings, true);
  let hip_at = 0.96;
  let knee_at = 0.52;

  mesh.add_by(&shape, &skin(), Shading::Round, |at| {
    // Above the hip the leg is the body's; over the hip it becomes the thigh's.
    let to_hip = blend(at.y, hip_at + BLEND / 2.0, hip_at - BLEND / 2.0);
    // Over the knee the thigh becomes the shin's.
    let to_knee = blend(at.y, knee_at + BLEND / 2.0, knee_at - BLEND / 2.0);

    if to_knee > 0 {
      // Below the knee: the knee's bone, blended back toward the hip's above it.
      Hung::on(knee)
        .with_blend(hip, 255 - to_knee)
        .dyed(Dye::Skin)
    } else {
      Hung::on(hip).with_blend(BODY, 255 - to_hip).dyed(Dye::Skin)
    }
  });
}

/// How much deeper a leg is front to back than it is across: a thigh is a little oval.
const LEG_DEPTH: f64 = 1.06;

/// Where the shoulder's bone takes over from the body's, in metres above the soles: the top
/// of the deltoid, where the arm leaves the trunk.
const ARM_SHOULDER_AT: f64 = 1.48;

/// Where the elbow's bone takes over from the shoulder's, in metres above the soles.
const ARM_ELBOW_AT: f64 = 1.18;

/// The bones a corner of the arm at `y` metres up follows, and by how much: the body's bone
/// above the shoulder, the shoulder's down the upper arm, and the elbow's down the forearm.
/// The arm's own skin and the sleeve over it both call this, so the two can never come
/// apart when the arm is posed.
#[must_use]
pub(super) fn arm_hung(y: f64, index: usize) -> Hung {
  let (shoulder, elbow) = (SHOULDERS[index], ELBOWS[index]);
  let to_shoulder = blend(
    y,
    ARM_SHOULDER_AT + BLEND / 2.0,
    ARM_SHOULDER_AT - BLEND / 2.0,
  );
  let to_elbow = blend(y, ARM_ELBOW_AT + BLEND / 2.0, ARM_ELBOW_AT - BLEND / 2.0);

  if to_elbow > 0 {
    Hung::on(elbow).with_blend(shoulder, 255 - to_elbow)
  } else {
    Hung::on(shoulder).with_blend(BODY, 255 - to_shoulder)
  }
}

/// The arm's radius and across-shift at `y` metres up, in metres, in the arm's own profile:
/// what a sleeve over the arm is built from, so that it follows the arm's taper exactly.
#[must_use]
pub(super) fn arm_profile_at(y: f64) -> (f64, f64) {
  // `ARM` runs from the top of the deltoid down, in falling heights.
  let Some(&(top, top_radius, top_shift)) = ARM.first() else {
    return (0.0, 0.0);
  };

  if y >= top {
    return (top_radius, top_shift);
  }

  for pair in ARM.windows(2) {
    let (high, low) = (pair[0], pair[1]);

    if y >= low.0 {
      let share = (high.0 - y) / (high.0 - low.0).max(f64::EPSILON);

      return (
        high.1 + (low.1 - high.1) * share,
        high.2 + (low.2 - high.2) * share,
      );
    }
  }

  let last = ARM[ARM.len() - 1];

  (last.1, last.2)
}

/// The heights an arm is built at, each with its radius and across-shift, in metres: the
/// arm's own stations at this level of detail. The arm's skin and the sleeve over it both
/// stand on these, so the cloth has the arm's own shape at every ring and cannot drift.
#[must_use]
pub(super) fn arm_stations(detail: &Detail) -> Vec<(f64, f64, f64)> {
  profile_stations(&ARM, detail.bands(ARM_RINGS).max(FEWEST_LIMB_RINGS))
}

/// One arm, from the top of the deltoid down to the wrist: the body's bone at the shoulder,
/// the shoulder's bone down the upper arm, and the elbow's bone down the forearm.
fn add_arm(mesh: &mut LifeMesh, detail: &Detail, index: usize, side: f64) {
  let sides = detail.sides(ARM_SIDES);
  let rings: Vec<Vec<Vec3>> = arm_stations(detail)
    .into_iter()
    .map(|(y, radius, shift)| {
      ring(
        Vec3::new((ARM_OUT + shift) * side, y, 0.0),
        radius,
        radius,
        sides,
      )
    })
    .collect();
  let shape = loft(&rings, true);

  mesh.add_by(&shape, &skin(), Shading::Round, |at| {
    arm_hung(at.y, index).dyed(Dye::Skin)
  });
}

/// How much of a corner at `y` metres up follows the hip on its own side rather than the
/// body, 0–255: the same rule the body's own skin follows at the crotch, so that a garment
/// over it moves with it and never stands off it. A sitter's seat and the hem of a tunic go
/// with the thighs together.
#[must_use]
pub(super) fn hip_share(y: f64) -> u8 {
  blend(y, HIP_AT + HIP_BLEND, HIP_AT - HIP_BLEND)
}

/// The hip on the `x` side of the middle: the first for a corner on the -x side.
#[must_use]
pub(super) fn hip_on(x: f64) -> usize {
  if x < 0.0 { HIPS[0] } else { HIPS[1] }
}

/// The half-width and half-depth of the trunk at `y` metres up, in metres: what a garment
/// over the body is offset from.
#[must_use]
pub(super) fn trunk_at(y: f64) -> (f64, f64) {
  profile_at(&TRUNK, y)
}
