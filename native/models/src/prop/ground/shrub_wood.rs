//! The woody frame of a shrub's clump: stems from the stool, branches and twigs.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::real;
use crate::shape::tube;

use super::dice::Dice;
use super::parts::Parts;
use super::shrub_look::ShrubLook;
use super::shrub_mass::Mass;

/// Branches each stem forks into, and twigs each branch forks into.
const FORKS: (usize, usize) = (3, 3);

/// How far out a stem forks into branches and a branch into twigs, and how far a twig
/// reaches, as shares of the way from the clump's middle to its outside.
const REACH: (f64, f64, f64) = (0.3, 0.72, 0.98);

/// How far a branch's bearing strays from its stem's, and a twig's from its branch's,
/// in radians.
const STRAY: (f64, f64) = (0.75, 0.4);

/// Radius of a branch and of a twig, as shares of the stem's.
const THINNER: (f64, f64) = (0.5, 0.2);

/// Sides round a stem up close.
const STEM_SIDES: usize = 7;

/// How far up a stem's direction points, least and most, as a share of its level
/// reach: stems fan from the stool, the middle ones nearly upright.
const STEM_LIFT: (f64, f64) = (0.3, 1.6);

/// How far from the clump's middle the stems leave the ground, as a share of its
/// radius: one stool.
const STOOL_SHARE: f64 = 0.14;

/// How far a stem bows outward at its middle, as a share of the clump's radius.
const STEM_BOW: f64 = 0.06;

/// How thick a stem is at its middle, as a share of its foot.
const STEM_TAPER: f64 = 0.8;

/// The share of the way along a stem at which it bows.
const HALFWAY: f64 = 0.5;

/// Sides round a twig.
const TWIG_SIDES: usize = 3;

/// How far the stems go below the ground, in metres. Same value as the 0.05 m every
/// prop was sunk by in `renderer/chunk-props.js`.
const SUNK: f64 = 0.05;

/// Adds the stems of one clump, their branches and twigs.
pub(super) fn wood(
  parts: &mut Parts,
  dice: &mut Dice,
  look: &ShrubLook,
  mass: &Mass,
  bark: Paint,
  detail: Detail,
) {
  let start = dice.angle();
  let foot = Vec3::new(mass.center.x, 0.0, mass.center.z);
  let thick = look.stem_radius;

  for stem in 0..look.stems {
    let turn = start + TAU * (real(stem) + dice.unit()) / real(look.stems);
    let level = Vec3::Z.turned_y(turn);
    let lift = dice.between(STEM_LIFT.0, STEM_LIFT.1);
    let toward = (level + Vec3::Y * lift).unit_or(Vec3::Y);
    let root = foot + level * (mass.radius * STOOL_SHARE * dice.unit()) - Vec3::Y * SUNK;
    let knee = mass.point(toward, REACH.0);
    let bow = root.lerp(knee, HALFWAY) + level * (mass.radius * STEM_BOW);

    // The stems show under the head at every level but the horizon's.
    if detail.lod != Lod::Horizon {
      parts.solid(
        tube(
          &[
            (root, thick),
            (bow, thick * STEM_TAPER),
            (knee, thick * THINNER.0),
          ],
          detail.sides(STEM_SIDES),
        ),
        bark.along(knee - root),
        Shading::Soft,
        true,
      );
    }

    for _ in 0..FORKS.0 {
      let way = (toward + dice.direction() * STRAY.0).unit_or(toward);
      let fork = mass.point(way, REACH.1);

      if detail.shows(thick * THINNER.0 * 2.0) && detail.lod != Lod::Far {
        parts.solid(
          tube(
            &[(knee, thick * THINNER.0), (fork, thick * THINNER.1)],
            detail.sides(STEM_SIDES),
          ),
          bark.along(fork - knee),
          Shading::Soft,
          true,
        );
      }

      for _ in 0..FORKS.1 {
        let way = (way + dice.direction() * STRAY.1).unit_or(way);

        if detail.lod == Lod::Near {
          let tip = mass.point(way, REACH.2);

          parts.solid(
            tube(&[(fork, thick * THINNER.1), (tip, 0.0)], TWIG_SIDES),
            bark.along(tip - fork),
            Shading::Soft,
            true,
          );
        }
      }
    }
  }
}
