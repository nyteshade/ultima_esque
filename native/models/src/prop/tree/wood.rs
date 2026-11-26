//! A tree's skeleton as bark: a ribbed, flaring trunk, round limbs and roots.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading};
use crate::number::real;
use crate::shape::{Shape, Station, scatter, sweep, tube};

use super::chance::spoke;
use super::limb::Limb;

/// How many sides the trunk has up close: enough for its ribs to show as ribs.
pub(super) const TRUNK_SIDES: usize = 28;

/// How many sides a bough has up close; each order after it has two thirds as many.
pub(super) const BOUGH_SIDES: usize = 10;

/// How many ribs run up a trunk: the buttressing between its main roots.
const RIBS: f64 = 5.0;

/// How deep the ribs are, as a share of the trunk's radius.
const RIB_DEPTH: f64 = 0.08;

/// How many finer ridges of bark run up a trunk, and how deep they are as a share of
/// the radius: the furrows of old bark.
const FURROWS: (f64, f64) = (13.0, 0.035);

/// How much wider the trunk is at the ground than at breast height, as a share: the
/// root flare of an open-grown tree is about half as wide again.
const FLARE: f64 = 0.55;

/// The height over which the flare dies away, in metres: it is gone by knee height.
const FLARE_HEIGHT: f64 = 0.45;

/// How far below the ground the trunk and roots go, in metres, so that no daylight
/// shows under a tree standing on a slope.
pub(super) const SUNK: f64 = 0.35;

/// How far bark is pushed in and out from point to point, as a share of the radius.
const BARK_ROUGHNESS: f64 = 0.05;

/// Seed of the bark's roughness. Any fixed number serves.
const BARK_SEED: u32 = 0x6261_726b;

/// A root's radius where it leaves the trunk, as a share of the trunk's.
const ROOT_SHARE: f64 = 0.5;

/// The course of a root from the trunk to its end, as (share of its reach, height, share
/// of its thickness) at each of its points. A height from 0 to 1 is a share of
/// the height the roots spring from above the ground and a negative one a share of [`SUNK`] below it: the
/// root leaves inside the trunk, arches down to the ground by the middle of its reach
/// and tapers to a point under the soil.
const ROOT_COURSE: [(f64, f64, f64); 4] = [
  (0.1, 1.0, 1.0),
  (0.3, 0.45, 0.9),
  (0.6, 0.1, 0.6),
  (1.0, -1.0, 0.0),
];

/// The outline of a trunk one metre in radius, with its ribs and furrows, as `sides`
/// points. Fewer sides than would show a ridge leave it out, so a coarse trunk is round
/// rather than jagged.
pub(super) fn trunk_outline(sides: usize, turn: f64) -> Vec<(f64, f64)> {
  let shows = |waves: f64| real(sides) >= waves * SIDES_PER_WAVE;

  (0..sides)
    .map(|side| {
      let angle = TAU * real(side) / real(sides);
      let ribs = if shows(RIBS) {
        RIB_DEPTH * (RIBS * angle + turn).cos()
      } else {
        0.0
      };
      let furrows = if shows(FURROWS.0) {
        FURROWS.1 * (FURROWS.0 * angle - turn).cos()
      } else {
        0.0
      };
      let radius = 1.0 + ribs + furrows;

      (radius * angle.cos(), radius * angle.sin())
    })
    .collect()
}

/// The fewest sides per ridge at which the ridge still shows as one: a peak and a
/// trough.
const SIDES_PER_WAVE: f64 = 2.0;

/// The trunk as a closed shape: its points swept by a ribbed outline that flares at the
/// foot and goes on below the ground.
fn trunk_shape(limb: &Limb, detail: Detail, turn: f64) -> Shape {
  let sides = detail.sides(TRUNK_SIDES);
  let Some(&(foot, foot_radius)) = limb.path.first() else {
    return Shape::new();
  };
  let flared =
    |at: Vec3, radius: f64| radius * (1.0 + FLARE * (-(at.y.max(0.0)) / FLARE_HEIGHT).exp());
  let length = limb.length().max(f64::MIN_POSITIVE);
  let flare_top = FLARE_HEIGHT * FLARE_REACH;
  let steps = detail.bands(FLARE_STEPS);
  let mut stations = vec![Station {
    at: foot - Vec3::Y * SUNK,
    scale: flared(foot, foot_radius),
  }];

  // The flare gets stations of its own, from the ground up, so that it curves.
  for step in 0..steps {
    let at = limb.at(flare_top * real(step) / real(steps) / length).0;

    stations.push(Station {
      at,
      scale: flared(at, foot_radius),
    });
  }

  let above: Vec<Station> = limb
    .thinned(detail.bands(limb.path.len().saturating_sub(1)))
    .into_iter()
    .filter(|(at, _)| at.y > flare_top)
    .map(|(at, radius)| Station {
      at,
      scale: flared(at, radius),
    })
    .collect();

  if above.is_empty() {
    // A trunk no taller than its flare still needs a top.
    stations.extend(limb.path.last().map(|&(at, radius)| Station {
      at,
      scale: flared(at, radius),
    }));
  }

  stations.extend(above);

  // The trunk ends in a blunt point among the feet of its boughs, not a sawn-off disc.
  if let Some(&(top, radius)) = limb.path.last() {
    let (_, heading) = limb.at(1.0);

    stations.push(Station {
      at: top + heading * (radius * CROWN_POINT),
      scale: 0.0,
    });
  }

  rough_bark(
    sweep(&trunk_outline(sides, turn), &stations, Vec3::Z, false),
    Vec3::ZERO,
    Vec3::Y,
  )
}

/// A shape with its surface pushed toward and away from an axis, point by point, as old
/// bark is furrowed. The axis runs through `through` along `axis` (one metre long).
pub(super) fn rough_bark(shape: Shape, through: Vec3, axis: Vec3) -> Shape {
  shape.bent(|point| {
    let along = axis * (point - through).dot(axis);
    let out = point - through - along;

    through + along + out * (1.0 + BARK_ROUGHNESS * scatter(point, BARK_SEED))
  })
}

/// How far past its last fork a trunk's blunt point reaches, as a multiple of its
/// radius there.
const CROWN_POINT: f64 = 1.6;

/// How many extra stations the flare at a trunk's foot is drawn with up close.
const FLARE_STEPS: usize = 5;

/// How far up the flare's own stations go, as a multiple of [`FLARE_HEIGHT`]: three
/// times the height the flare falls to a third over, where it is all but gone.
const FLARE_REACH: f64 = 3.0;

/// The roots at a trunk's foot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Roots {
  /// How many there are.
  pub(super) count: usize,
  /// How far they reach, as a multiple of the trunk's radius.
  pub(super) reach: f64,
  /// Height at which they leave the trunk, in metres.
  pub(super) spring: f64,
}

/// The roots that flare from a trunk's foot, each a closed tapering tube that dives
/// into the ground.
fn roots(mesh: &mut Mesh, limb: &Limb, roots: &Roots, detail: Detail, paint: &Paint, turn: f64) {
  let (count, reach) = (roots.count, roots.reach);
  let Some(&(foot, radius)) = limb.path.first() else {
    return;
  };

  if !detail.shows(radius * ROOT_SHARE) {
    return;
  }

  for root in 0..count {
    // Roots run out along the trunk's ribs.
    let out = spoke(Vec3::Y, TAU * real(root) / real(count) + turn / RIBS);
    let thick = radius * ROOT_SHARE;
    let path: Vec<(Vec3, f64)> = ROOT_COURSE
      .iter()
      .map(|&(along, level, girth)| {
        let height = if level >= 0.0 {
          roots.spring * level
        } else {
          SUNK * level
        };

        (
          foot + out * (radius * reach * along) + Vec3::Y * height,
          thick * girth,
        )
      })
      .collect();

    mesh.add(
      &tube(&path, detail.sides(BOUGH_SIDES)),
      paint,
      Shading::Soft,
    );
  }
}

/// Adds the bark of a skeleton to `mesh`: the trunk, its roots, and every limb of order
/// `deepest` or less.
pub(super) fn add_wood(
  mesh: &mut Mesh,
  limbs: &[Limb],
  deepest: u32,
  roots_of: &Roots,
  detail: Detail,
  paint: &Paint,
  turn: f64,
) {
  for limb in limbs.iter().filter(|limb| limb.order <= deepest) {
    if limb.order == 0 {
      mesh.add(&trunk_shape(limb, detail, turn), paint, Shading::Soft);
      roots(mesh, limb, roots_of, detail, paint, turn);
    } else {
      // Each order has two thirds the sides of the one before: it is about that much
      // thinner on screen.
      let sides = real(BOUGH_SIDES) * SIDES_KEPT.powi(i32::try_from(limb.order - 1).unwrap_or(0));
      // Twigs bend by less than their own width between forks, so past the branches a
      // limb is drawn in half as many spans.
      let spans = limb.path.len().saturating_sub(1) / if limb.order > BRANCH_ORDER { 2 } else { 1 };
      let path = limb.thinned(detail.bands(spans));

      mesh.add(
        &tube(&path, detail.sides(crate::number::nearest(sides))),
        paint,
        Shading::Soft,
      );
    }
  }
}

/// The order of limb that counts as a branch: boughs are 1, branches 2, twigs more.
const BRANCH_ORDER: u32 = 2;

/// The share of its parent's sides a limb of the next order is drawn with.
const SIDES_KEPT: f64 = 2.0 / 3.0;
