//! A cooking hearth: a fireplace with a crane, a hanging pot and a spit.

use std::f64::consts::PI;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::tube;

use super::super::extent::Extent;
use super::super::form::rounded;
use super::super::home::{
  DOG_UPRIGHT, DOGS_AT, FIREBACK, HEARTHSTONE, JAMB_DEPTH, fire_z, fireplace, hearth_light,
  opening_of,
};
use super::super::kit::Kit;
use super::super::palette::{iron, plain, stone};
use super::super::piece::Piece;
use super::super::piece_extent::HEARTH_DEPTH;

/// Half the thickness of the crane's and the spit's iron, in metres: inch-square bar.
const BAR: f64 = 0.012;

/// Sides of a bar: forged square stock, at every level.
const BAR_SIDES: usize = 4;

/// Height of the crane's arm above the hearthstone, in metres: under the lintel, with
/// room for a pot and its hook over the flames.
const CRANE_HEIGHT: f64 = 1.0;

/// How far the crane's arm reaches from its post, as a share of the opening: past the
/// middle of the fire.
const CRANE_REACH: f64 = 0.62;

/// How far in from the west jamb the crane's post stands, in metres.
const CRANE_INSET: f64 = 0.06;

/// Radius of the pot at its belly, in metres: a three-gallon cauldron.
const POT: f64 = 0.17;

/// Height of the pot, in metres.
const POT_HEIGHT: f64 = 0.26;

/// The pot's outline, each (share of its belly's radius, share of its height): a round
/// bottom, the belly, a neck and a flared rim, then its mouth down to the pottage.
const POT_OUTLINE: [(f64, f64); 8] = [
  (0.0, 0.0),
  (0.6, 0.06),
  (1.0, 0.4),
  (0.85, 0.82),
  (0.95, 1.0),
  (0.85, 1.0),
  (0.8, 0.86),
  (0.0, 0.84),
];

/// Sides of the pot up close.
const POT_SIDES: usize = 16;

/// How far below the crane's arm the pot's rim hangs, in metres: on a pot hook.
const POT_HANG: f64 = 0.3;

/// How many straight lengths the pot's bail is drawn in, up close.
const BAIL_STEPS: usize = 8;

/// How far up the firedogs' uprights the spit rests, as a share of their height: on
/// the hooks forged near their tops.
const SPIT_SHARE: f64 = 0.85;

/// Height of the spit above the hearthstone, in metres.
const SPIT_HEIGHT: f64 = DOG_UPRIGHT * SPIT_SHARE;

/// How far the spit's crank stands out beyond the east firedog, in metres.
const CRANK: f64 = 0.16;

/// The joint on the spit: half its length and its radius, in metres. A leg of mutton.
const JOINT: (f64, f64) = (0.17, 0.075);

/// Colour of roasting meat.
const ROAST: [u8; 3] = [0x8a, 0x4a, 0x2f];

/// Sides of the joint up close.
const JOINT_SIDES: usize = 12;

/// The dripping pan under the spit: its width, height and depth, in metres.
const PAN: [f64; 3] = [0.5, 0.03, 0.2];

/// The room a cooking hearth takes: a hearth's.
pub(in crate::furniture) fn cooking_hearth_extent(width: f64, height: f64) -> Extent {
  Extent::floor(width, HEARTH_DEPTH, height)
}

/// A cooking hearth `width` metres wide whose breast rises to `height`: a fireplace
/// with its fire, an iron crane swung over it carrying a cauldron, and before the fire
/// a spit across the firedogs with a joint on it over a dripping pan.
pub(in crate::furniture) fn cooking_hearth(kit: &mut Kit, piece: &Piece, width: f64, height: f64) {
  hearth_light(kit, width);

  if kit.is_stand_in() {
    kit.stand_in(piece, &stone());

    return;
  }

  fireplace(kit, width, height);

  let opening = opening_of(width);
  let back = -HEARTH_DEPTH / 2.0;
  let front = back + JAMB_DEPTH;

  if !kit.shows(POT) {
    return;
  }

  // The crane: a post by the west jamb, an arm from its head and a brace under it.
  let post = Vec3::new(
    -opening / 2.0 + CRANE_INSET,
    HEARTHSTONE,
    back + FIREBACK + CRANE_INSET,
  );
  let head = post + Vec3::Y * CRANE_HEIGHT;
  let reach = Vec3::new(opening * CRANE_REACH, 0.0, fire_z() - post.z);
  let tip = head + reach;

  kit.bar(&iron(), post, head + Vec3::Y * BAR, BAR, BAR_SIDES);
  kit.bar(&iron(), head, tip, BAR, BAR_SIDES);
  kit.bar(
    &iron(),
    post + Vec3::Y * (CRANE_HEIGHT * BRACE_FROM),
    head + reach * BRACE_TO,
    BAR,
    BAR_SIDES,
  );

  // The pot on its hook, a little in from the arm's tip.
  let hung = head + reach * POT_ALONG;
  let rim = hung - Vec3::Y * POT_HANG;
  let foot = rim - Vec3::Y * POT_HEIGHT;

  kit.spindle(&iron(), &POT_OUTLINE, (POT, POT_HEIGHT), POT_SIDES, foot);
  kit.bar(
    &iron(),
    hung,
    rim + Vec3::Y * (POT * BAIL_RISE),
    BAR / 2.0,
    BAR_SIDES,
  );

  let steps = kit.detail.bands(BAIL_STEPS).max(2);
  let bail: Vec<(Vec3, f64)> = (0..=steps)
    .map(|step| {
      let (sin, cos) = (PI * real(step) / real(steps)).sin_cos();

      (
        rim + Vec3::new(POT * POT_OUTLINE[4].0 * cos, POT * BAIL_RISE * sin, 0.0),
        BAR / 2.0,
      )
    })
    .collect();

  kit.solid(tube(&bail, BAR_SIDES), &iron(), Shading::Soft);

  // The spit, on the hooks of the firedogs' uprights, with its crank to the east.
  let spit_z = front - BAR * 4.0;
  let spit_y = HEARTHSTONE + SPIT_HEIGHT;
  let (west, east) = (-opening * DOGS_AT - BAR * 4.0, opening * DOGS_AT + CRANK);
  let east = east.min(width / 2.0 - BAR * 2.0);

  kit.bar(
    &iron(),
    Vec3::new(west, spit_y, spit_z),
    Vec3::new(east, spit_y, spit_z),
    BAR / 2.0,
    BAR_SIDES,
  );
  kit.bar(
    &iron(),
    Vec3::new(east, spit_y - CRANK / 2.0, spit_z),
    Vec3::new(east, spit_y + BAR, spit_z),
    BAR / 2.0,
    BAR_SIDES,
  );

  let joint = Vec3::new(0.0, spit_y, spit_z);

  kit.body(
    &plain(ROAST),
    &rounded(
      &[
        (
          joint - Vec3::X * JOINT.0,
          JOINT.1 * JOINT_TAPER,
          JOINT.1 * JOINT_TAPER,
        ),
        (joint, JOINT.1, JOINT.1),
        (
          joint + Vec3::X * JOINT.0,
          JOINT.1 * JOINT_TAPER,
          JOINT.1 * JOINT_TAPER,
        ),
      ],
      Vec3::Z,
      Vec3::Y,
      JOINT_ENDS,
    ),
    JOINT_SIDES,
  );
  kit.worn(
    &iron(),
    PAN,
    Vec3::new(
      0.0,
      HEARTHSTONE,
      (front + PAN[2] / 2.0).min(HEARTH_DEPTH / 2.0 - PAN[2] / 2.0),
    ),
  );
}

/// How far up the crane's post its brace starts, as a share of the arm's height.
const BRACE_FROM: f64 = 0.55;

/// How far along the arm its brace meets it, as a share of the arm's reach.
const BRACE_TO: f64 = 0.6;

/// How far along the arm the pot hangs, as a share of the arm's reach.
const POT_ALONG: f64 = 0.85;

/// How high the pot's bail stands over its rim, in belly radii.
const BAIL_RISE: f64 = 0.8;

/// How much thinner the joint is at its ends than in its middle.
const JOINT_TAPER: f64 = 0.6;

/// How many steps round each end of the joint off.
const JOINT_ENDS: usize = 3;
