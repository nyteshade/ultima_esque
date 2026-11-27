//! A kitchen-garden bed of cabbages in rows.
//!
//! Each cabbage is a pale heart in a rosette of broad outer leaves, two whorls of
//! them cupped round it. Every level of detail draws the same rosettes, round the same
//! hearts, with fewer and broader leaves farther off: a whorl always covers the same
//! ring of ground, so the bed keeps its outline and its colour. From far off, where a
//! leaf is a few pixels, each cabbage is a rounded lump; on the horizon the bed is a
//! bank of green.

use std::f64::consts::{PI, TAU};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{index, real, whole};
use crate::shape::Shape;

use crate::landmark::kit::{Chance, Kit};
use crate::landmark::palette::CABBAGE_GREEN;

use super::garden_soil::{BED, RIDGE, row_at, soil};

/// How many rows of cabbages the bed has: at 0.5 m between rows.
const ROWS: usize = 3;

/// How far apart the cabbages stand in a row, in metres: 18 in, the spacing for
/// drumhead cabbage.
const SPACING: f64 = 0.45;

/// Radius of a cabbage's heart, in metres: an 8 in head.
const HEART: f64 = 0.1;

/// How much paler the heart is than the outer leaves: the tight inner leaves see
/// little sun and stay a whitish green.
const HEART_TONE: f64 = 1.45;

/// How many times the heart is cut up close.
const HEART_CUTS: u32 = 1;

/// Radius of a whole cabbage over its outer leaves, in metres.
const SPREAD: f64 = 0.24;

/// How many leaves each whorl has up close: a drumhead cabbage shows eight to ten
/// wrapper leaves round its heart, in two rings.
const LEAVES: usize = 8;

/// The two whorls of outer leaves, lowest first: where each leaf starts and ends, as
/// shares of [`SPREAD`] out from the stalk, and how high it starts and ends, in
/// metres above the soil. The low whorl spreads nearly flat; the inner one cups up
/// round the heart.
const WHORLS: [((f64, f64), (f64, f64)); 2] =
  [((0.25, 1.0), (0.02, 0.09)), ((0.2, 0.75), (0.05, 0.19))];

/// How far a leaf's two edges curl up above its middle at its tip, in metres: an
/// outer cabbage leaf is a shallow spoon.
const CURL: f64 = 0.03;

/// How much more of the ring each leaf spans than its even share, so that the leaves
/// of a whorl overlap at their edges as real leaves do.
const OVERLAP: f64 = 0.3;

/// How wide a leaf is at its base, as a share of its width at the tip: leaves narrow
/// to their stalks.
const STALK: f64 = 0.4;

/// The widest curve of a whorl one piece of a leaf may span, in radians: an eighth of
/// a turn.
const LEAST_CURVE: f64 = PI / 4.0;

/// How many pieces a leaf is cut into from stalk to tip, and across, up close.
const LEAF_CUTS: (usize, usize) = (3, 2);

/// How many brightnesses the leaves are painted in, and how far the brightest and the
/// darkest are from the middle: sun leaves, shade leaves and the ones between.
const TONES: (usize, f64) = (3, 0.18);

/// How far the outer leaves are stirred by the wind, 0 to 1.
const LEAF_WIND: f64 = 0.15;

/// A cabbage drawn as one lump from far off: its width and its height, as shares of
/// [`SPREAD`] (its middle is at the soil, so half of it stands above): as much ground
/// as its rosette covers, the leaves overlapping by [`OVERLAP`] and the ground between
/// their stalks showing, and as tall as the inner whorl stands.
const LUMP: (f64, f64) = (1.0, 0.62);

/// The rows drawn as one bank on the horizon: its height as a share of [`SPREAD`], its
/// width as a share of the bed's, and how far its top is rounded off, as a share of
/// its width and height.
const BANK: (f64, f64, f64) = (0.75, 0.66, 0.3);

/// Seed of the plants. Any fixed number serves.
const SEED: u32 = 7_401;

/// Builds the bed, its rows running along x.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let green = Paint::new(CABBAGE_GREEN, Surface::Leaf).blown(Wind::Even(LEAF_WIND));
  let along = whole(BED.0 / SPACING).max(1);
  let mut chance = Chance::new(SEED, 0);
  let mut plants: Vec<(Vec3, f64)> = Vec::new();

  kit.collide(Collider::rect(0.0, 0.0, BED.0 / 2.0, BED.1 / 2.0, RIDGE.0));
  soil(&mut kit, ROWS);

  for row in 0..ROWS {
    for at in 0..along {
      let x = BED.0 * ((real(at) + 0.5) / real(along) - 0.5) + chance.about(SPACING / 10.0);

      plants.push((
        Vec3::new(x, RIDGE.0, row_at(row, ROWS)),
        chance.between(0.75, 1.1),
      ));
    }
  }

  if kit.is_horizon() {
    // On the horizon the rows are one bank of green, as tall as the plants and as
    // wide as they cover together.
    kit.bank(
      [BED.0 - SPACING / 2.0, SPREAD * BANK.0, BED.1 * BANK.1],
      Vec3::Y * RIDGE.0,
      ((BED.1 * BANK.1 * BANK.2, SPREAD * BANK.0 * BANK.2), 0.0),
      &green,
    );

    return kit.finish();
  }

  if !kit.is_close() {
    // From far off, where a leaf is a few pixels, each cabbage is one rounded lump as
    // wide as its rosette covers the ground and as tall as it stands.
    for (number, &(place, size)) in plants.iter().enumerate() {
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(size * LUMP.0, size * LUMP.1, size * LUMP.0))
        .moved(place);

      kit.rock(
        SPREAD,
        HEART_CUTS,
        0.1,
        SEED + u32::try_from(number).unwrap_or(0),
        &frame,
        &green,
      );
    }

    return kit.finish();
  }

  let mut cards = vec![Shape::new(); TONES.0];

  for (number, &(place, size)) in plants.iter().enumerate() {
    let heart = Frame::IDENTITY
      .scaled(Vec3::new(size, size * 0.85, size))
      .moved(place + Vec3::Y * (HEART * size * 0.7));
    let mut turn = Chance::new(SEED, u32::try_from(number).unwrap_or(0) + 1);

    kit.rock(
      HEART,
      HEART_CUTS,
      0.08,
      SEED + u32::try_from(number).unwrap_or(0),
      &heart,
      &green.toned(HEART_TONE),
    );
    rosette(&kit, (place, size, turn.angle()), &mut cards);
  }

  for (tone, card) in cards.iter().enumerate() {
    let factor = 1.0 + TONES.1 * (real(tone) - real(TONES.0 - 1) / 2.0);

    kit.sheet_shaded(card, &green.toned(factor), Shading::Soft);
  }

  kit.finish()
}

/// Adds the two whorls of outer leaves of the cabbage at `plant.0`, `plant.1` times
/// its usual size and turned `plant.2` radians, to `cards`, one card for each tone.
fn rosette(kit: &Kit, plant: (Vec3, f64, f64), cards: &mut [Shape]) {
  let (place, size, turn) = plant;
  let detail = kit.detail();
  let leaves = detail.sides(LEAVES);
  let share = TAU / real(leaves);
  let half = share / 2.0 * (1.0 + OVERLAP);
  // A leaf is cut across at least as often as keeps each piece within a curve of
  // the ring, however few and broad the leaves: a broad leaf drawn as one flat
  // chord would cut across its own ring and leave the ground under it bare.
  let across = detail
    .bands(LEAF_CUTS.1)
    .max(whole((2.0 * half / LEAST_CURVE).ceil()));
  let along = detail.bands(LEAF_CUTS.0);
  // Each piece is a chord of the curve it stands for, and is drawn as much farther
  // out as keeps the ring it covers as large.
  let piece = 2.0 * half / real(across);
  let fuller = (piece / piece.sin()).sqrt();

  for (whorl, &((start, end), (low, high))) in WHORLS.iter().enumerate() {
    for leaf in 0..leaves {
      // The upper whorl's leaves sit over the gaps of the lower's.
      let middle = turn + share * (real(leaf) + 0.5 * real(whorl));
      let point = |t: f64, u: f64| {
        let out = SPREAD * size * (start + (end - start) * t) * fuller;
        let width = STALK + (1.0 - STALK) * t;
        let angle = middle + (2.0 * u - 1.0) * half * width;
        let curl = CURL * size * t * (2.0 * u - 1.0).powi(2);
        let up = (low + (high - low) * (t * PI / 2.0).sin()) * size + curl;

        place + Vec3::new(out * angle.cos(), up, out * angle.sin())
      };
      let Some(card) = cards.get_mut((leaf + whorl) % TONES.0) else {
        continue;
      };
      let first = index(card.points.len());

      for t in 0..=along {
        for u in 0..=across {
          card.point(point(real(t) / real(along), real(u) / real(across)));
        }
      }

      for t in 0..along {
        for u in 0..across {
          let at = |t: usize, u: usize| first + index(t * (across + 1) + u);

          // Wound so that the leaf's own normal faces up, as its upper side does.
          card.quad(at(t, u), at(t, u + 1), at(t + 1, u + 1), at(t + 1, u));
        }
      }
    }
  }
}
