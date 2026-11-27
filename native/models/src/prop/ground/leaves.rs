//! Small flat leaves, singly and in clusters.

use crate::math::Vec3;
use crate::shape::Shape;

use super::dice::Dice;

/// Where a leaf is widest, as a share of its length from the stalk: a third of the way
/// along, as an ovate leaf (hazel, hawthorn, privet) is.
const WIDEST_AT: f64 = 0.35;

/// How far a cluster's leaves turn away from the way the twig points, as a share: near
/// one, they splay to every side while still favouring outward.
const SPLAY: f64 = 0.9;

/// Adds one leaf to `shape`: a kite of two triangles from `root`, `length` metres along
/// `along` and `width` across, lying in the plane of `along` and `aside` (both one metre
/// long).
pub(super) fn leaf(
  shape: &mut Shape,
  root: Vec3,
  along: Vec3,
  aside: Vec3,
  length: f64,
  width: f64,
) {
  let shoulder = root + along * (length * WIDEST_AT);
  let stalk = shape.point(root);
  let left = shape.point(shoulder - aside * (width / 2.0));
  let tip = shape.point(root + along * length);
  let right = shape.point(shoulder + aside * (width / 2.0));

  shape.quad(stalk, right, tip, left);
}

/// Places a cluster of `count` leaves: each rooted within `spread` metres of `middle`,
/// pointing every way but mostly along `outward`. `place` is given each leaf's root, the
/// way it points and the way across it (both one metre long), and adds the leaf.
pub(super) fn cluster(
  dice: &mut Dice,
  middle: Vec3,
  outward: Vec3,
  count: usize,
  spread: f64,
  mut place: impl FnMut(Vec3, Vec3, Vec3),
) {
  for _ in 0..count {
    let along = (outward + dice.direction() * SPLAY).unit_or(outward);
    let aside = along.cross(dice.direction()).unit_or(along.any_square());
    let root = middle + dice.direction() * (spread * dice.unit());

    place(root, along, aside);
  }
}
