//! One length of a carved limb: an arm's or a leg's shape between two joints.

use crate::math::Vec3;
use crate::mesh::Paint;

use super::super::super::form::Ring;
use super::super::super::kit::Kit;

/// How far beyond each joint a length of limb is closed, as a share of its radius
/// there: a shallow dome, buried in the next length.
const CLOSED: f64 = 0.5;

/// A length of limb of `paint` from `from` to `to`, round in section, its radius at
/// each of `girths` (share of the way along, radius in metres) and closed with a
/// shallow dome at each end: an upper arm swelling at the shoulder plate, a forearm
/// flaring to the cuff of its gauntlet.
pub(super) fn limb(
  kit: &mut Kit,
  paint: &Paint,
  from: Vec3,
  to: Vec3,
  girths: &[(f64, f64)],
  near_sides: usize,
) {
  let (Some(&first), Some(&last)) = (girths.first(), girths.last()) else {
    return;
  };
  let along = (to - from).unit_or(Vec3::Y);
  let across = along.any_square();
  let up = along.cross(across);
  let mut rings = vec![Ring::tip(from - along * (first.1 * CLOSED))];

  rings.extend(girths.iter().map(|&(share, radius)| Ring {
    center: from.lerp(to, share),
    across: across * radius,
    up: up * radius,
  }));
  rings.push(Ring::tip(to + along * (last.1 * CLOSED)));
  kit.body(paint, &rings, near_sides);
}
