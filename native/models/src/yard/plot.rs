//! A vegetable plot inside a low wattle fence: ridged soil with rows of cabbages,
//! leeks and kale.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::{prism, quad_sheet};

use crate::landmark::kit::{Chance, Kit};
use crate::landmark::palette::{CABBAGE_GREEN, EARTH, RAIL_BROWN};

use super::hurdle::run;

/// How far apart the rows are, in metres. Same value as in
/// `renderer/interiors/yard/plot.js`: room to hoe between.
const ROW: f64 = 0.9;

/// Height of the soil in a furrow and on a ridge, in metres. plot.js raised the bed
/// 0.1 m; the rows are earthed up as much again.
const SOIL: (f64, f64) = (0.08, 0.18);

/// How far in from the fence the planting starts, in metres. Same value as in plot.js.
const MARGIN: f64 = 0.4;

/// Height of the wattle fence, in metres: knee height, to keep hens and rabbits out.
const WATTLE: f64 = 0.55;

/// How far inside the plot's edge the middle of the fence's weave runs, in metres: its
/// driven posts stand outside the weave and still inside the plot.
const INSET: f64 = 0.11;

/// The three crops, row by row in turn: how far apart the plants stand in the row,
/// how wide each grows and how tall, in metres, and how many leaves each carries up
/// close. Cabbages 18 in apart, leeks 6 in, kale 2 ft and knee high.
const CROPS: [(f64, f64, f64, usize); 3] = [
  (0.45, 0.24, 0.26, 30),
  (0.15, 0.06, 0.5, 6),
  (0.6, 0.3, 0.6, 46),
];

/// Colours of the crops' leaves. The first is the cabbage of plot.js, the third its
/// tall plants.
const GREENS: [[u8; 3]; 3] = [[0x6f, 0xa0, 0x5a], CABBAGE_GREEN, [0x4f, 0x8a, 0x3c]];

/// How wide the heart of a plant is under its leaves, as a share of the plant.
const HEART: f64 = 0.6;

/// How much darker a plant's shaded heart is than its leaves.
const HEART_TONE: f64 = 0.8;

/// Length and width of a cabbage's or a kale's leaf, in metres, and the width of a
/// leek's.
const LEAF: (f64, f64, f64) = (0.2, 0.15, 0.035);

/// How tall a row drawn from far off as one green bank is, as a share of its plants'
/// height, and how wide, as a share of a plant's width: the rounded tops and the
/// leaves that reach out between the plants, taken together.
const BANK: (f64, f64) = (0.75, 1.4);

/// How far in from each side the top of a row's bank is rounded off, as a share of
/// its width: a quarter, the round of the plants' heads on either side of the row.
const BANK_SHOULDER: f64 = 0.25;

/// How far the leaves are stirred by the wind, 0 to 1.
const LEAF_WIND: f64 = 0.2;

/// How far the soil's colour wanders, as a share.
const SOIL_MOTTLE: f64 = 0.12;

/// Seed of the plants. Any fixed number serves.
const SEED: u32 = 5_503;

/// Builds a plot `width` by `depth` metres, its rows running along x.
pub(super) fn build(width: f64, depth: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let earth = Paint::new(EARTH, Surface::Earth).mottled(SOIL_MOTTLE);
  let (half_width, half_depth) = (width / 2.0, depth / 2.0);
  let rows = whole((depth - 2.0 * MARGIN) / ROW).max(1);
  let row_at = |row: usize| (real(row) - real(rows - 1) / 2.0) * ROW;
  let inside = (width - 2.0 * INSET, depth - 2.0 * INSET);

  kit.collide(Collider::rect(0.0, 0.0, half_width, half_depth, WATTLE));

  // The soil, earthed up along each row.
  let mut section = vec![
    (-inside.1 / 2.0, 0.0),
    (inside.1 / 2.0, 0.0),
    (inside.1 / 2.0, SOIL.0),
  ];

  if kit.is_close() {
    for row in (0..rows).rev() {
      let middle = row_at(row);

      section.push((middle + ROW / 5.0, SOIL.1));
      section.push((middle - ROW / 5.0, SOIL.1));
      section.push((middle - ROW / 2.0, SOIL.0));
    }
  }

  section.push((-inside.1 / 2.0, SOIL.0));
  // On the horizon the soil is under the green that stands for the crops.
  if !kit.is_horizon() {
    // A prism carried along -x has its side axis along +z.
    kit.add(
      &prism(
        &section,
        Vec3::X * (inside.0 / 2.0),
        Vec3::X * (-inside.0 / 2.0),
        Vec3::Y,
      ),
      &earth,
      Shading::Soft,
    );
  }

  // The fence: four runs of wattle, one along each side; on the horizon, where only
  // its colour is seen, each run is one card.
  for (turn, length, off) in [
    (0.0, width, half_depth - INSET),
    (FRAC_PI_2, depth, half_width - INSET),
    (2.0 * FRAC_PI_2, width, half_depth - INSET),
    (3.0 * FRAC_PI_2, depth, half_width - INSET),
  ] {
    kit.within(Frame::at(Vec3::Z * off).turned_y(turn));

    if kit.is_horizon() {
      let along = length - 2.0 * INSET;

      kit.sheet(
        &quad_sheet(Vec3::X * (-along / 2.0), Vec3::X * along, Vec3::Y * WATTLE),
        &Paint::new(RAIL_BROWN, Surface::Wood),
      );
    } else {
      run(&mut kit, length - 2.0 * INSET, WATTLE);
    }
  }

  kit.outside();

  let run_length = width - 2.0 * MARGIN;

  if kit.is_horizon() {
    // The crops as one green bed, as high as the tallest row's bank, which is what
    // shows over the fence from the side, falling over the bare margin inside the
    // fence to the soil at its foot.
    let tallest = SOIL.1 + CROPS.iter().map(|crop| crop.2).fold(0.0, f64::max) * BANK.0;

    kit.bank(
      [inside.0, tallest, inside.1],
      Vec3::ZERO,
      ((MARGIN - INSET, tallest - SOIL.0), 0.0),
      &Paint::new(GREENS[0], Surface::Leaf),
    );

    return kit.finish();
  }

  let mut chance = Chance::new(SEED, 0);

  for row in 0..rows {
    let (apart, wide, tall, leaves) = CROPS[row % CROPS.len()];
    let green = Paint::new(GREENS[row % GREENS.len()], Surface::Leaf).blown(Wind::Even(LEAF_WIND));
    let count = whole(run_length / apart).max(1);
    let z = row_at(row);
    let plant = move |index: usize| {
      Vec3::new(
        run_length * ((real(index) + 0.5) / real(count) - 0.5),
        SOIL.1,
        z,
      )
    };

    if !kit.is_close() {
      // From far off a row is a green bank.
      kit.bank(
        [run_length, tall * BANK.0, wide * BANK.1],
        Vec3::new(0.0, SOIL.1, z),
        (
          (wide * BANK.1 * BANK_SHOULDER, wide * BANK.1 * BANK_SHOULDER),
          wide * BANK.1 / 2.0,
        ),
        &green,
      );

      continue;
    }

    if row % CROPS.len() == 1 {
      // Leeks: a fan of strap leaves from each.
      kit.blades(
        count * leaves,
        (tall, LEAF.2),
        |chance| plant(chance.below(count)),
        &green,
        SEED + u32::try_from(row).unwrap_or(0),
      );

      continue;
    }

    for index in 0..count {
      let size = chance.between(0.8, 1.1);
      // Up close the lump is the plant's heart, inside its leaves; from farther off
      // it is the whole plant, its outer leaves lying half out beyond its heart.
      let (across, tone) = if kit.is_near() {
        (wide * HEART, HEART_TONE)
      } else {
        (wide + LEAF.0 / 4.0, 1.0)
      };
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(across * size, tall * size * 0.5, across * size))
        .moved(plant(index) + Vec3::Y * (tall * size * 0.4));

      kit.rock(1.0, 1, 0.12, chance.seed(), &frame, &green.toned(tone));
    }

    if kit.is_near() {
      kit.leaves(
        count * leaves,
        (LEAF.0, LEAF.1),
        |chance| {
          let turn = chance.angle();
          let out = Vec3::new(turn.cos(), 0.0, turn.sin());
          let lift = chance.between(0.15, 1.0);

          (
            plant(chance.below(count))
              + out * (wide * (1.0 - lift * 0.5))
              + Vec3::Y * (tall * lift),
            out * (1.2 - lift) + Vec3::Y * (0.3 + lift),
          )
        },
        &green,
        SEED + u32::try_from(row).unwrap_or(0),
      );
    }
  }

  kit.finish()
}
