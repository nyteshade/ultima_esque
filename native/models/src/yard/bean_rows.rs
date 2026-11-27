//! A kitchen-garden bed of climbing beans on crossed poles.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::Shape;

use crate::landmark::kit::{Kit, THIN_SIDES};
use crate::landmark::palette::{BEAN_GREEN, POLE_BROWN};

use super::garden_soil::{BED, RIDGE, soil};

/// How far apart the pairs of poles stand along the row, in metres: 18 in.
const PAIR_APART: f64 = 0.45;

/// How far each side of the row's middle the poles' feet are, in metres, and the
/// height they cross at: 8 ft hazel poles tied at 6 ft over a ridge pole.
const POLES: (f64, f64) = (0.4, 1.85);

/// Length of a pole, in metres, and its radius.
const POLE: (f64, f64) = (2.4, 0.014);

/// How many leaves each pole carries up close, and a leaf's length and width in
/// metres.
const LEAVES: (usize, f64, f64) = (70, 0.1, 0.08);

/// How far a leaf stands off its pole, at most, in metres.
const BUSHY: f64 = 0.12;

/// How many green points stand for the row on the horizon: together a third of the row's side, which is what the
/// leaves cover.
const HORIZON_POINTS: usize = 6;

/// Half the width of one such point at its foot, in metres.
const HORIZON_FOOT: f64 = 0.26;

/// How far the leaves are stirred by the wind, 0 to 1.
const LEAF_WIND: f64 = 0.35;

/// Seed of the leaves. Any fixed number serves.
const SEED: u32 = 7_403;

/// Builds the bed, its row of crossed poles running along x.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let pole = Paint::new(POLE_BROWN, Surface::Wood);
  let green = Paint::new(BEAN_GREEN, Surface::Leaf).blown(Wind::Even(LEAF_WIND));
  let pairs = whole(BED.0 / PAIR_APART).max(2);
  // Where the pole on `side` of pair `pair` is, `share` of the way up it.
  let reach = POLE.0 / POLES.0.hypot(POLES.1);
  let on_pole = move |pair: usize, side: f64, share: f64| {
    let x = (BED.0 - PAIR_APART) * (real(pair) / real(pairs - 1) - 0.5);
    let up = share * reach;

    Vec3::new(x, RIDGE.0 + POLES.1 * up, side * POLES.0 * (1.0 - up))
  };
  // Where the poles on `side` stand in the soil, at `x` along the row.
  let on_foot = |x: f64, side: f64| Vec3::new(x, RIDGE.0, side * POLES.0);

  kit.collide(Collider::rect(0.0, 0.0, BED.0 / 2.0, POLES.0, POLES.1));
  soil(&mut kit, 2);

  if !kit.is_horizon() {
    for pair in 0..pairs {
      for side in [-1.0, 1.0] {
        kit.rod(
          (on_pole(pair, side, 0.0), POLE.1),
          (on_pole(pair, side, 1.0), POLE.1 * 0.6),
          THIN_SIDES,
          &pole,
        );
      }
    }

    kit.rod(
      (
        Vec3::new(-BED.0 / 2.0, RIDGE.0 + POLES.1 + POLE.1, 0.0),
        POLE.1,
      ),
      (
        Vec3::new(BED.0 / 2.0, RIDGE.0 + POLES.1 + POLE.1, 0.0),
        POLE.1,
      ),
      THIN_SIDES,
      &pole,
    );
  }

  if kit.is_horizon() {
    // The leafy poles as a row of tall green points on each side of the crossed
    // poles, leaning in to meet at the top as the poles do, covering what the leaves
    // cover seen from across the bed and turned to the sky as the leaves on a leaning
    // pole are.
    let mut points = Shape::new();

    for side in [-1.0, 1.0] {
      for point in 0..HORIZON_POINTS {
        let x = BED.0 * ((real(point) + 0.5) / real(HORIZON_POINTS) - 0.5);
        let first = points.point(on_foot(x - HORIZON_FOOT, side));

        points.point(on_foot(x + HORIZON_FOOT, side));
        points.point(Vec3::new(x, RIDGE.0 + POLES.1 * reach, 0.0));

        // Wound so that each point's own normal looks out of the row and up.
        if side > 0.0 {
          points.triangle(first, first + 1, first + 2);
        } else {
          points.triangle(first, first + 2, first + 1);
        }
      }
    }

    kit.sheet(&points, &green);

    return kit.finish();
  }

  kit.leaves_up_to(
    pairs * 2 * LEAVES.0,
    (LEAVES.1, LEAVES.2),
    BUSHY * 1.5,
    |chance| {
      let side = if chance.unit() < 0.5 { -1.0 } else { 1.0 };
      let at = on_pole(chance.below(pairs), side, chance.between(0.03, 0.88));
      let off = Vec3::new(chance.about(1.0), chance.about(0.6), chance.about(1.0));

      (at + off * BUSHY, off + Vec3::Z * side)
    },
    &green,
    SEED,
  );
  kit.finish()
}
