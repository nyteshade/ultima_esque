//! A kitchen-garden bed of leeks in rows.
//!
//! Each leek is a white shank earthed up in the ridge, from whose top its leaves fan
//! out in one flat plane, arching over as they grow. Every level draws the same
//! fans on the same shanks, their leaves cut into fewer pieces farther off, each fan
//! as wide and as tall: the bed keeps its outline and its colour. Only on the horizon is
//! each row one card of green.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{index, real, whole};
use crate::shape::{Shape, quad_sheet};

use crate::landmark::kit::{Chance, Kit, THIN_SIDES};
use crate::landmark::palette::{CABBAGE_GREEN, LINEN};

use super::garden_soil::{BED, RIDGE, row_at, soil};

/// How many rows of leeks the bed has: a foot apart.
const ROWS: usize = 5;

/// How far apart the leeks stand in a row, in metres: 6 in.
const SPACING: f64 = 0.15;

/// Length of a leek's leaf and its width at the foot, in metres: knee high by autumn,
/// an inch and a half across.
const LEAF: (f64, f64) = (0.5, 0.035);

/// How many leaves a leek fans out.
const LEAVES: usize = 6;

/// How far the outermost leaves of a fan lean from upright at their foot, in radians,
/// and how much farther each leaf bends over by its tip, as a share of its own lean
/// and as a turn added whatever its lean: a leek's fan opens like a hand, the outer
/// leaves arching over most.
const FAN: (f64, f64, f64) = (0.55, 1.2, 0.25);

/// How far a fan is turned from the line of its row, at most, in radians.
const FAN_TURN: f64 = 0.35;

/// How wide a leaf still is at its tip, as a share of its foot.
const TIP: f64 = 0.35;

/// How many steps a leaf's midrib is traced in, whatever it is cut into: a multiple of
/// every count of pieces a level cuts it into, so that each cut falls on a step.
const CURVE_STEPS: usize = 60;

/// The fewest pieces a leaf is cut into along its length: two, which still bend.
const LEAST_LEAF_CUTS: usize = 2;

/// How many pieces a leaf is cut into along its length, up close.
const LEAF_CUTS: usize = 5;

/// Height and radius of the blanched shank that shows above the soil, in metres.
const SHANK: (f64, f64) = (0.1, 0.016);

/// How many brightnesses the leaves are painted in, and how far the brightest and the
/// darkest are from the middle: the inner leaves are paler and bluer than the outer.
const TONES: (usize, f64) = (3, 0.15);

/// How tall the card a row is drawn as on the horizon stands above the ridge, as a
/// share of a leaf's length: as much as the fans cover seen from the side.
const BANK: f64 = 0.27;

/// How far the leaves are stirred by the wind at their tips, 0 to 1.
const LEAF_WIND: f64 = 0.25;

/// Seed of the plants. Any fixed number serves.
const SEED: u32 = 7_402;

/// Builds the bed, its rows running along x.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let green = Paint::new(CABBAGE_GREEN, Surface::Leaf).blown(Wind::Rising {
    foot: RIDGE.0,
    top: RIDGE.0 + LEAF.0 / LEAF_WIND,
  });
  // The rows stop a fan's reach short of the bed's ends, so that the leaves of the
  // end leeks hang over the bed and not past it: a gardener's line ends at the board.
  let row = BED.0 - 2.0 * reach();
  let along = whole(row / SPACING).max(1);

  kit.collide(Collider::rect(0.0, 0.0, BED.0 / 2.0, BED.1 / 2.0, RIDGE.0));
  soil(&mut kit, ROWS);

  if kit.is_horizon() {
    // On the horizon each row of leeks is one card along it, as tall as the fans
    // cover seen from the side and leaning as their leaves do; what the leaves cover
    // seen from above is painted on it and on the ridges (see `built_alike`).
    for row in 0..ROWS {
      // Leaning as the fans' outer leaves do, every other row the other way.
      let lean = if row % 2 == 0 { FAN.0 } else { -FAN.0 };

      kit.sheet(
        &quad_sheet(
          Vec3::new(-BED.0 / 2.0 + SPACING / 2.0, RIDGE.0, row_at(row, ROWS)),
          Vec3::X * (BED.0 - SPACING),
          (Vec3::Y * lean.cos() + Vec3::Z * lean.sin()) * (LEAF.0 * BANK / lean.cos()),
        ),
        &green,
      );
    }

    return kit.finish();
  }

  let mut cards = vec![Shape::new(); TONES.0];

  for number in 0..along * ROWS {
    let foot = Vec3::new(
      row * ((real(number % along) + 0.5) / real(along) - 0.5),
      RIDGE.0,
      row_at(number / along, ROWS),
    );
    // Each fan is turned its own way, the same at every level, but about the line of
    // the row: leeks are dibbled in with their fans along the row, so that each row's
    // leaves do not shade the next.
    let turn = Chance::new(SEED, u32::try_from(number).unwrap_or(0)).about(FAN_TURN);

    // The shank is drawn at every level: pale as it is, it shows between the fans
    // seen along the rows.
    {
      kit.rod(
        (foot - Vec3::Y * SHANK.1, SHANK.1),
        (foot + Vec3::Y * SHANK.0, SHANK.1 * 0.9),
        THIN_SIDES,
        &Paint::new(LINEN, Surface::Leaf),
      );
    }

    fan(&kit, foot + Vec3::Y * SHANK.0, turn, &mut cards);
  }

  for (tone, card) in cards.iter().enumerate() {
    let factor = 1.0 + TONES.1 * (real(tone) - real(TONES.0 - 1) / 2.0);

    kit.sheet_shaded(card, &green.toned(factor), Shading::Soft);
  }

  kit.finish()
}

/// Adds the fan of leaves of one leek, from the top of its shank at `top`, its plane
/// turned `turn` radians from the row, to `cards`, one card for each tone.
fn fan(kit: &Kit, top: Vec3, turn: f64, cards: &mut [Shape]) {
  let detail = kit.detail();
  // Every level draws all the leaves, each as broad as it is: they lie in one plane,
  // so from above a fan is one leaf broad and from the side it is all of them, and
  // fewer, broader leaves would be broader from above and as broad from the side.
  // Farther off each is cut into fewer pieces, but never fewer than two: a leaf of
  // one piece is a straight blade that stands up where the leaf arches over.
  let cuts = detail.bands(LEAF_CUTS).max(LEAST_LEAF_CUTS);
  let plane = Vec3::X.turned_y(turn);
  let flat = Vec3::Y.cross(plane);

  for leaf in 0..LEAVES {
    // The outermost leaves lean as far at every level, so that the fan is as wide
    // however few leaves it is drawn with.
    let lean = FAN.0 * (2.0 * real(leaf) / real(LEAVES - 1) - 1.0);
    let Some(card) = cards.get_mut(leaf % TONES.0) else {
      continue;
    };
    let first = index(card.points.len());
    let rib: Vec<Vec3> = midrib(lean)
      .into_iter()
      .map(|(out, up)| top + plane * out + Vec3::Y * up)
      .collect();

    for cut in 0..=cuts {
      let share = real(cut) / real(cuts);
      let at = rib
        .get(whole(share * real(CURVE_STEPS)).min(CURVE_STEPS))
        .copied()
        .unwrap_or(top);
      let half = LEAF.1 / 2.0 * (1.0 - (1.0 - TIP) * share);

      card.point(at - flat * half);
      card.point(at + flat * half);
    }

    for cut in 0..cuts {
      let (a, b) = (first + index(cut * 2), first + index(cut * 2 + 2));

      // Wound so that the leaf's own normal faces up, as the upper side of a leaf
      // leaning out of the fan does, whichever way it leans.
      if lean >= 0.0 {
        card.quad(a, b, b + 1, a + 1);
      } else {
        card.quad(a, a + 1, b + 1, b);
      }
    }
  }
}

/// The midrib of a leaf leaning `lean` radians from upright at its foot, traced finely
/// from its foot to its tip: how far out along its fan and how far up each point is,
/// in metres. Each level's pieces of the leaf run between points of it, so that a
/// leaf of few pieces lies on the same curve as one of many.
fn midrib(lean: f64) -> Vec<(f64, f64)> {
  let bend = lean * FAN.1 + FAN.2 * lean.signum();
  let step = LEAF.0 / real(CURVE_STEPS);
  let mut rib = vec![(0.0, 0.0)];

  for at in 0..CURVE_STEPS {
    let middle = (real(at) + 0.5) / real(CURVE_STEPS);
    let angle = lean + bend * middle * middle;
    let (out, up) = rib.last().copied().unwrap_or((0.0, 0.0));

    rib.push((out + step * angle.sin(), up + step * angle.cos()));
  }

  rib
}

/// How far out of its shank a fan reaches, in metres: the farthest its outermost
/// leaves go.
fn reach() -> f64 {
  midrib(FAN.0)
    .into_iter()
    .fold(0.0, |far, (out, _)| f64::max(far, out.abs()))
}
