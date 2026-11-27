//! Lianas: the woody climbers that hang from a rainforest tree's crown.

use std::f64::consts::{PI, TAU};

use world::rng::Mulberry32;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint};
use crate::number::{real, whole};
use crate::prop::tree::chance::{between, spoke};
use crate::prop::tree::timber::{SUNK, add_stem};

use super::node::Node;

/// Radius of a liana's stem, in metres: a mature one is 3 to 5 cm through.
const RADIUS: f64 = 0.02;

/// A liana hangs from a limb whose radius is between these, in metres: stout enough to
/// have carried it up, not the trunk itself.
const HANGS_FROM: (f64, f64) = (0.04, 0.2);

/// How far a liana bows out of the straight line from its limb to the ground, as a
/// share of its length: it hangs slack.
const BOW: f64 = 0.06;

/// Joints a liana is drawn with up close, and its sides.
const CUT: (usize, usize) = (10, 5);

/// Mixed into a tree's seed for its lianas. Any fixed number serves.
const LIANA_SALT: u32 = 0x6c69_616e;

/// Adds `count` lianas, each hanging from one of the tree's limbs to the ground.
pub(super) fn add_lianas(
  mesh: &mut Mesh,
  nodes: &[Node],
  count: usize,
  paint: &Paint,
  detail: Detail,
  seed: u32,
) {
  let mut rng = Mulberry32::new(seed ^ LIANA_SALT);
  let limbs: Vec<&Node> = nodes
    .iter()
    .filter(|node| !node.bare && node.radius >= HANGS_FROM.0 && node.radius <= HANGS_FROM.1)
    .collect();

  if limbs.is_empty() || !detail.shows(RADIUS * 2.0) {
    return;
  }

  for _ in 0..count {
    let from = limbs[whole(rng.next_f64() * real(limbs.len())).min(limbs.len() - 1)].at;
    let bow = spoke(Vec3::Y, between(&mut rng, 0.0, TAU)) * (BOW * from.y);
    // It reaches the ground a little way from under the limb it hangs from.
    let foot = Vec3::new(from.x, -SUNK, from.z) + bow;
    let joints = detail.bands(CUT.0).max(2);
    let path: Vec<(Vec3, f64)> = (0..=joints)
      .map(|joint| {
        let share = real(joint) / real(joints);

        (from.lerp(foot, share) + bow * (PI * share).sin(), RADIUS)
      })
      .collect();

    add_stem(mesh, &path, detail.sides(CUT.1), Vec3::X, |_| 1.0, paint);
  }
}
