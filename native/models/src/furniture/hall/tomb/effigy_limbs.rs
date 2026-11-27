//! The limbs of a recumbent effigy: arms bent in prayer, legs, feet and sword.

use crate::math::Vec3;
use crate::mesh::Paint;

use super::super::super::form::{Ring, rounded};
use super::super::super::kit::Kit;
use super::canon::{
  ANKLE, ARM_RADII, CHEST_DEPTH_HALF, CROTCH, FOOT, HAND, HEADS, HIP_HALF, KNEE, LEG_RADII,
  SHOULDER_HALF, SHOULDERS, UPPER_ARM,
};
use super::effigy::{PLATE, SIDES};
use super::limb::limb;

/// Radius of the pauldron on each shoulder and of the couter on each elbow, and of the
/// poleyn on each knee, in heads.
const JOINTS: (f64, f64, f64) = (0.3, 0.24, 0.31);

/// How far apart the legs lie at the hip, in heads from the middle to each one's axis.
const LEG_APART: f64 = 0.37;

/// How high the joined hands' wrists are above the slab, and their fingertips, in
/// heads: the hands slope up from the breast toward the chin.
pub(super) const HANDS_HEIGHT: (f64, f64) = (1.15, 1.5);

/// Where the wrists lie along the body, in heads from the crown: over the breastbone.
const WRISTS_AT: f64 = 2.45;

/// Half the thickness of the two palms pressed together and half the width of a
/// palm, in heads.
const PALMS: (f64, f64) = (0.13, 0.2);

/// The sword at the left side: half its blade's width, its thickness, where its guard
/// lies and where its point, in heads from the crown, and half the guard's width.
const SWORD: (f64, f64, f64, f64, f64) = (0.07, 0.07, 3.75, 7.0, 0.35);

/// How far below the knee the calf is fullest, in heads.
const CALF_BELOW_KNEE: f64 = 0.7;

/// An upturned foot as cross-sections from the heel to the toes, each (share of the
/// foot's length up from the slab, half-width, half-depth in heads): the heel, the
/// instep and the ball of the foot.
const FOOT_SECTIONS: [(f64, f64, f64); 3] =
  [(0.13, 0.17, 0.22), (0.55, 0.17, 0.16), (0.88, 0.14, 0.1)];

/// How much narrower the hands are at the wrists and the fingertips than at the palm.
const FINGERS: f64 = 0.7;

/// How much thicker than its blade a sword's guard and grip are.
const HILT: f64 = 1.4;

/// How far a foot's toe is turned out for each head it rises: feet at rest fall open.
const TOES_OUT: f64 = 0.15;

/// The upper arm's girth, each (share of the way from shoulder to elbow, radius in
/// heads): full under the pauldron, slimmer down the rerebrace, flaring into the
/// couter at the elbow.
const UPPER_ARM_GIRTHS: [(f64, f64); 4] = [
  (0.0, ARM_RADII[0]),
  (0.3, ARM_RADII[0] + PLATE),
  (0.8, ARM_RADII[1]),
  (1.0, JOINTS.1),
];

/// The forearm's girth, each (share of the way from elbow to wrist, radius in heads):
/// the couter, the vambrace tapering to the wrist, and the flared cuff of the gauntlet.
const FOREARM_GIRTHS: [(f64, f64); 5] = [
  (0.0, JOINTS.1),
  (0.2, ARM_RADII[1]),
  (0.72, ARM_RADII[2]),
  (0.8, ARM_RADII[2] + PLATE * 1.5),
  (1.0, ARM_RADII[2] + PLATE / 2.0),
];

/// The dome of a pauldron: the share of its radius at its shoulder, the height of the
/// shoulder and the height of its crown, in radii.
const PAULDRON: (f64, f64, f64) = (0.8, 0.3, 0.5);

/// How far above and below the knee the poleyn's swell runs, in heads.
const POLEYN: f64 = 0.22;

/// The arms bent in prayer, the legs, the feet and the sword.
pub(super) fn limbs(kit: &mut Kit, paint: &Paint, crown: Vec3, head: f64) {
  let at = |along: f64, aside: f64, up: f64| crown + Vec3::new(aside, up, along) * head;
  let joints = kit.shows(JOINTS.1 * head);
  let wrist = at(WRISTS_AT, 0.0, HANDS_HEIGHT.0);

  for side in [-1.0, 1.0] {
    let shoulder = at(
      SHOULDERS + ARM_RADII[0],
      side * (SHOULDER_HALF - ARM_RADII[0] / 4.0),
      CHEST_DEPTH_HALF,
    );
    // The upper arm lies along the body; its elbow rests just off the slab.
    let elbow = at(
      SHOULDERS + ARM_RADII[0] + UPPER_ARM,
      side * (SHOULDER_HALF + ARM_RADII[1] / 2.0),
      ARM_RADII[1] + PLATE * 2.0,
    );
    let hand = wrist + Vec3::X * (side * PALMS.0 * head);

    // The arm in two lengths, each with the swell of its plate: the rerebrace under
    // the shoulder and the couter's flare at the elbow; the vambrace and the cuff of
    // the gauntlet at the wrist.
    let scaled = |girths: &[(f64, f64)]| -> Vec<(f64, f64)> {
      girths
        .iter()
        .map(|&(share, radius)| (share, radius * head))
        .collect()
    };

    limb(
      kit,
      paint,
      shoulder,
      elbow,
      &scaled(&UPPER_ARM_GIRTHS),
      SIDES.1,
    );
    limb(kit, paint, elbow, hand, &scaled(&FOREARM_GIRTHS), SIDES.1);

    if joints {
      // The pauldron: a shallow dome of plate over the point of the shoulder.
      kit.turned(
        paint,
        &[
          (JOINTS.0 * head, 0.0),
          (JOINTS.0 * head * PAULDRON.0, JOINTS.0 * head * PAULDRON.1),
          (0.0, JOINTS.0 * head * PAULDRON.2),
        ],
        SIDES.1,
        shoulder + Vec3::Y * (ARM_RADII[0] * head * PAULDRON.1),
      );
    }

    // A leg: hip, knee, calf and ankle, lying on the slab.
    let leg = side * LEG_APART;
    let section = |along: f64, radius: f64| Ring {
      center: at(along, leg, radius),
      across: Vec3::X * (radius * head),
      up: Vec3::Y * (radius * head),
    };

    kit.body(
      paint,
      &[
        Ring::tip(at(CROTCH - LEG_RADII[0], leg, LEG_RADII[0])),
        section(CROTCH, LEG_RADII[0]),
        section(KNEE - POLEYN, LEG_RADII[1]),
        section(KNEE, JOINTS.2),
        section(KNEE + POLEYN, LEG_RADII[1]),
        section(KNEE + CALF_BELOW_KNEE, LEG_RADII[2]),
        section(ANKLE, LEG_RADII[3]),
        Ring::tip(at(ANKLE + LEG_RADII[3], leg, LEG_RADII[3])),
      ],
      SIDES.1,
    );

    // A foot, its sole against the beast and its toe turned up and a little out.
    let mut foot = vec![Ring::tip(at(HEADS - LEG_RADII[3], leg, 0.0))];

    foot.extend(
      FOOT_SECTIONS
        .iter()
        .map(|&(up, half_width, half_depth)| Ring {
          center: at(
            HEADS - half_depth,
            leg + side * up * FOOT * TOES_OUT,
            up * FOOT,
          ),
          across: Vec3::X * (half_width * head),
          up: Vec3::Z * (half_depth * head),
        }),
    );
    foot.push(Ring::tip(at(
      HEADS - FOOT_SECTIONS[2].2,
      leg + side * FOOT * TOES_OUT,
      FOOT,
    )));
    kit.body(paint, &foot, SIDES.1);
  }

  // The hands: two palms pressed together, sloping up toward the chin.
  let reach = (HAND * HAND - (HANDS_HEIGHT.1 - HANDS_HEIGHT.0).powi(2))
    .max(0.0)
    .sqrt();
  let tips = at(WRISTS_AT - reach, 0.0, HANDS_HEIGHT.1 - PALMS.0);
  let along = (tips - wrist).unit_or(Vec3::Y);

  kit.body(
    paint,
    &rounded(
      &[
        (wrist, PALMS.0 * head, PALMS.1 * head * FINGERS),
        (wrist.lerp(tips, 0.5), PALMS.0 * head, PALMS.1 * head),
        (tips, PALMS.0 * head * FINGERS, PALMS.1 * head * FINGERS),
      ],
      Vec3::X,
      Vec3::X.cross(along),
      1,
    ),
    SIDES.1,
  );

  if !kit.shows(SWORD.4 * head) {
    return;
  }

  // The sword, laid along the left leg from the hip.
  let (half_width, thick, guard, point, half_guard) = SWORD;
  let beside = HIP_HALF + PLATE * 2.0 + half_width;
  let blade = [
    half_width * 2.0 * head,
    thick * head,
    (point - guard) * head,
  ];

  kit.worn(paint, blade, at((guard + point) / 2.0, beside, 0.0));
  kit.worn(
    paint,
    [
      half_guard * 2.0 * head,
      thick * HILT * head,
      thick * HILT * head,
    ],
    at(guard, beside, 0.0),
  );
  kit.worn(
    paint,
    [thick * HILT * head, thick * HILT * head, HAND * head],
    at(guard - HAND / 2.0, beside, 0.0),
  );
}
