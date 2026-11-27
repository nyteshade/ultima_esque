//! A conifer's boughs, and the needles on all of them.

use std::f64::consts::TAU;

use rules::color::{Rgb, lerp, srgb_to_linear};
use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::number::{nearest, real};
use crate::prop::tree::chance::{GOLDEN_ANGLE, between, spoke};

use super::bough::{Bough, Needles};
use super::core::add_core;
use super::kind::Conifer;

/// How much one individual's crown width, and one bough's length, differ from the
/// kind's, as a share either way.
pub(super) const VARIETY: f64 = 0.12;

/// How much the distance from one whorl to the next differs from year to year, as a
/// share either way: good years and bad.
const YEAR_VARIETY: f64 = 0.2;

/// How much one bough's pitch differs from its whorl's, either way, in degrees.
const PITCH_VARIETY: f64 = 8.0;

/// The share of the boughs at the foot of the crown that have died and broken off; none
/// at its top, and in proportion between.
const LOST_LOW: f64 = 0.15;

/// Length of a bough between whorls, as a share of a whorl bough's at the same height:
/// they are the leader's weaker side shoots and stay about two thirds as long.
const BETWEEN_SHARE: f64 = 0.65;

/// Mixed into a tree's seed for its needles. Any fixed number serves.
const NEEDLE_SALT: u32 = 0x6e65_6564;

/// The boughs of one tree, lowest whorl first.
pub(super) fn boughs(kind: &Conifer, rng: &mut Mulberry32) -> Vec<Bough> {
  let mut boughs = Vec::new();
  let turn = between(rng, 0.0, TAU);
  let (mut height, mut whorl) = (kind.crown_foot, 0_usize);

  while height < kind.height - kind.whorl_spacing {
    let rise = kind.rise(height);
    let count =
      nearest(real(kind.whorl) * between(rng, 1.0 - YEAR_VARIETY, 1.0 + YEAR_VARIETY)).max(3);
    let pitch =
      (kind.pitch_degrees.0 + (kind.pitch_degrees.1 - kind.pitch_degrees.0) * rise).to_radians();

    // A bough low in the crown is likelier to have died and broken off, shaded out by
    // those above: the gaps that break a real crown's tiers.
    let lost = |rng: &mut Mulberry32, rise: f64| rng.next_f64() < LOST_LOW * (1.0 - rise);

    for bough in 0..count {
      let bearing = turn
        + GOLDEN_ANGLE * real(whorl)
        + TAU * (real(bough) + between(rng, -VARIETY, VARIETY)) / real(count);
      let grown = Bough {
        foot: Vec3::Y * height,
        out: spoke(Vec3::Y, bearing),
        length: kind.reach(height) * between(rng, 1.0 - VARIETY, 1.0 + VARIETY),
        pitch: pitch + between(rng, -PITCH_VARIETY, PITCH_VARIETY).to_radians(),
        rise,
      };

      if !lost(rng, rise) {
        boughs.push(grown);
      }
    }

    let year = kind.spacing_at(rise) * between(rng, 1.0 - YEAR_VARIETY, 1.0 + YEAR_VARIETY);

    // The weaker boughs between this whorl and the next, spread up the year's growth.
    for bough in 0..kind.between_whorls {
      let own = height + year * (real(bough) + 1.0) / real(kind.between_whorls + 1);

      let grown = Bough {
        foot: Vec3::Y * own,
        out: spoke(Vec3::Y, between(rng, 0.0, TAU)),
        length: kind.reach(own) * BETWEEN_SHARE * between(rng, 1.0 - VARIETY, 1.0 + VARIETY),
        pitch: pitch + between(rng, -PITCH_VARIETY, PITCH_VARIETY).to_radians(),
        rise: kind.rise(own),
      };

      if !lost(rng, grown.rise) {
        boughs.push(grown);
      }
    }

    height += year;
    whorl += 1;
  }

  boughs
}

/// The colours of a bough's needles: at its foot and at its end.
fn needle_colors(kind: &Conifer, rise: f64) -> (Rgb, Rgb) {
  let [old, middle, young] = kind.needles.map(srgb_to_linear);
  let here = if rise < 0.5 {
    lerp(old, middle, rise * 2.0)
  } else {
    lerp(middle, young, rise * 2.0 - 1.0)
  };

  (here, lerp(here, young, 0.5))
}

/// Adds every bough's needles to `mesh` as `needles` says, and the old shoots of its
/// inner part that make the crown's dark core.
pub(super) fn add_needles(
  mesh: &mut Mesh,
  kind: &Conifer,
  boughs: &[Bough],
  needles: Needles,
  seed: u32,
) {
  let mut rng = Mulberry32::new(seed ^ NEEDLE_SALT);

  for bough in boughs {
    let colors = needle_colors(kind, bough.rise);

    bough.add_needles(mesh, kind, needles, colors, &mut rng);
    add_core(mesh, kind, bough, colors);
  }
}
