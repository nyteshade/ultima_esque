//! The loose straw of a haystack: the fringe hanging from its eave and the ends that
//! stand out of its sides.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::number::{real, whole};
use crate::shape::Shape;

use super::dice::Dice;

/// Length of a hanging straw, in metres: the eave's last course is left untrimmed.
const FRINGE_LENGTH: f64 = 0.2;

/// Width of a hanging wisp of straw, in metres: a few stalks together.
const WISP_WIDTH: f64 = 0.014;

/// The shortest straw, as a share of the longest.
const SHORTEST: f64 = 0.4;

/// How far a hanging straw's tip stands out from the eave, in metres either way.
const FRINGE_SPLAY: f64 = 0.02;

/// Length of a straw end standing out of the side, in metres.
const END_LENGTH: f64 = 0.09;

/// How far a straw end droops from straight out, as a share: it hangs down the side.
const END_DROOP: f64 = 1.1;

/// One wisp from `root` to `tip`, its width along `along` (one metre long).
fn wisp(shape: &mut Shape, root: Vec3, along: Vec3, tip: Vec3) {
  let a = shape.point(root - along * (WISP_WIDTH / 2.0));
  let b = shape.point(root + along * (WISP_WIDTH / 2.0));
  let end = shape.point(tip);

  shape.triangle(a, b, end);
}

/// The ragged fringe of `count` straws hanging from an eave `radius` metres out and
/// `level` metres up.
pub(super) fn fringe(dice: &mut Dice, count: usize, radius: f64, level: f64) -> Shape {
  let mut shape = Shape::new();

  for straw in 0..count {
    let turn = TAU * (real(straw) + dice.unit()) / real(count.max(1));
    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
    let along = Vec3::new(-turn.sin(), 0.0, turn.cos());
    let root = out * radius + Vec3::Y * level;
    let tip = root - Vec3::Y * (FRINGE_LENGTH * dice.between(SHORTEST, 1.0))
      + out * dice.between(-FRINGE_SPLAY, FRINGE_SPLAY)
      + along * dice.between(-FRINGE_SPLAY, FRINGE_SPLAY);

    wisp(&mut shape, root, along, tip);
  }

  shape
}

/// `count` straw ends standing out of a stack's side, whose outline from foot to
/// shoulder is `side` as (radius, height) points.
pub(super) fn straw_ends(dice: &mut Dice, count: usize, side: &[(f64, f64)]) -> Shape {
  let mut shape = Shape::new();
  let spans = side.len().saturating_sub(1);

  for _ in 0..count {
    let turn = dice.angle();
    let place = dice.unit() * real(spans);
    let (Some(&(low_radius, low)), Some(&(high_radius, high))) =
      (side.get(whole(place)), side.get(whole(place) + 1))
    else {
      continue;
    };
    let share = place - place.floor();
    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
    let along = Vec3::new(-turn.sin(), 0.0, turn.cos());
    let root = out * (low_radius + (high_radius - low_radius) * share)
      + Vec3::Y * (low + (high - low) * share);
    let reach = END_LENGTH * dice.between(SHORTEST, 1.0);
    let toward =
      (out - Vec3::Y * (END_DROOP * dice.unit()) + along * dice.between(-1.0, 1.0)).unit_or(out);

    wisp(&mut shape, root, along, root + toward * reach);
  }

  shape
}
