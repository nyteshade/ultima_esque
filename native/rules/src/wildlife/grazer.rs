//! How a grazing animal moves its legs and its neck: walking, standing with its head to
//! the grass, lying down, and plodding along on a lead. Mirrors
//! `renderer/wildlife/grazer-gait.js`; `grazer.js` itself only builds the animal's shape.

use std::f64::consts::PI;

use world::js_number::{element, min, sin};

use crate::frame_step::frame_length;

/// How many legs a grazer has. Their order is the order the model hinges them in, and the
/// order of [`LEG_BEATS`]: front left, front right, hind left, hind right. Same value as
/// `GRAZER_LEGS` in grazer-gait.js.
pub const GRAZER_LEGS: usize = 4;

/// How far a walking animal's legs swing each way, in radians. Same value as
/// `WALK_SWING`.
pub const WALK_SWING: f64 = 0.45;

/// How far the legs are folded under an animal lying down, in radians: forelegs forward.
/// Same value as `LYING_FOLD`.
pub const LYING_FOLD: f64 = 1.45;

/// A whole stride, in radians. Same value as `STRIDE`.
const STRIDE: f64 = PI * 2.0;

/// How long after the hind foot of its own side a fore foot is set down, as a share of a
/// stride. A grazing animal walks in four beats, one foot at a time: left hind, left
/// fore, right hind, right fore. At a quarter the four beats are even; at a half each
/// fore foot lands with the hind foot opposite and the walk has become a trot. A cow or a
/// deer at a walk is between the two, nearer the even walk, so that a hind foot and the
/// fore foot opposite it come down close together (here a fifth of a stride apart)
/// without ever landing at once. Same value as `FORE_AFTER_HIND`.
const FORE_AFTER_HIND: f64 = 0.3;

/// The two hind feet, and so the two fore feet, are set down half a stride apart. Same
/// value as `SIDE_AFTER_SIDE`.
const SIDE_AFTER_SIDE: f64 = 0.5;

/// When in the stride each leg is furthest forward, as a share of a stride, in the order
/// of the legs: front left, front right, hind left, hind right. The left hind leg leads
/// the count; the right hind follows it by [`SIDE_AFTER_SIDE`] and each fore leg follows
/// the hind leg of its own side by [`FORE_AFTER_HIND`]. No two are alike, so no two legs
/// swing together. Same values as `LEG_BEATS`.
pub const LEG_BEATS: [f64; GRAZER_LEGS] = [
  FORE_AFTER_HIND,
  SIDE_AFTER_SIDE + FORE_AFTER_HIND,
  0.0,
  SIDE_AFTER_SIDE,
];

/// The first of the hind legs: legs before it fold forward, the rest back. Same value as
/// `FIRST_HIND_LEG`.
const FIRST_HIND_LEG: f64 = 2.0;

/// How far the neck is lowered at a walk, in radians: carried level. Same value as
/// `NECK_WALKING`.
const NECK_WALKING: f64 = 0.1;

/// How far the neck is lowered while the animal is lying, in radians. Same value as
/// `NECK_LYING`.
const NECK_LYING: f64 = 0.45;

/// How far the neck is lowered while the animal stands and grazes, in radians: right
/// down to the grass. Same value as `NECK_GRAZING`.
const NECK_GRAZING: f64 = 1.25;

/// An animal more than this far down, 0–1, holds its neck as one lying. Same value as
/// `LYING_FROM`.
const LYING_FROM: f64 = 0.5;

/// The share of the way to where it should be the neck goes in a second. Same value as
/// `NECK_EASE`.
const NECK_EASE: f64 = 2.0;

/// How far a mule's legs swing at a full plod, in radians. Same value as `PLOD_SWING`.
const PLOD_SWING: f64 = 0.4;

/// A mule's legs swing in full once it is pulled along one part in this of a tile in a
/// frame, and less for less. Same value as `PLOD_FULL`.
const PLOD_FULL: f64 = 400.0;

/// How far a mule on a lead carries its neck lowered, in radians. Same value as
/// `MULE_NECK`.
pub const MULE_NECK: f64 = 0.25;

/// Says how far a leg is swung in a stride: its turn about its hip, in radians, forward
/// above zero. `stride` is how far through its stride the animal is, in radians; `index`
/// is which leg, from 0 (front left, front right, hind left, hind right), a number as
/// JavaScript has it; `swing` is how far the legs swing each way, in radians. Each leg
/// swings as the others do, as much later in the stride as [`LEG_BEATS`] sets it. Not a
/// number for an index that is no leg. Mirrors `legSwing`.
#[must_use]
pub fn leg_swing(stride: f64, index: f64, swing: f64) -> f64 {
  let beat = element(&LEG_BEATS, index).unwrap_or(f64::NAN);

  sin(stride - beat * STRIDE) * swing
}

/// Says how one leg of a grazer in a herd is held, as its turn about its hip in radians:
/// swinging at a walk, and otherwise folded under the animal as far as it has lain
/// `down`, 0–1. Mirrors `grazerLeg`.
#[must_use]
pub fn grazer_leg(index: f64, walking: bool, stride: f64, down: f64) -> f64 {
  if walking {
    return leg_swing(stride, index, WALK_SWING);
  }

  (if index < FIRST_HIND_LEG {
    LYING_FOLD
  } else {
    -LYING_FOLD
  }) * down
}

/// Moves a grazer's neck a frame of `dt` seconds, taken as `frame_length` has it, nearer
/// to where it should be, and gives
/// how far it is then lowered, in radians. `neck` is how far it is lowered now; `down`
/// how far the animal has lain down, 0–1. Mirrors `grazerNeck`.
#[must_use]
pub fn grazer_neck(neck: f64, walking: bool, down: f64, dt: f64) -> f64 {
  let wanted = if walking {
    NECK_WALKING
  } else if down > LYING_FROM {
    NECK_LYING
  } else {
    NECK_GRAZING
  };

  neck + (wanted - neck) * min(1.0, frame_length(dt) * NECK_EASE)
}

/// Says how far a pack mule's legs swing each way as it is led, in radians: nothing while
/// it stands, and no more than a full plod. `pull` is how far the lead pulled the mule
/// along this frame, in tiles. Mirrors `muleSwing`.
#[must_use]
pub fn mule_swing(pull: f64) -> f64 {
  PLOD_SWING * min(1.0, pull * PLOD_FULL)
}
