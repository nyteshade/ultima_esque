//! A standing iron candlestick.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::number::real;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::iron;
use super::super::piece::Piece;
use super::super::wares::taper;

/// Radius the three feet stand at, in metres: a stand as tall as a man's chest needs a
/// foot and a half of spread to stay up when brushed.
const SPREAD: f64 = 0.23;

/// Height of the drip pan, in metres: 1.15, the flame at eye height above it.
const PAN_HEIGHT: f64 = 1.15;

/// Height of the hub where the three feet meet the stem, in metres.
const HUB: f64 = 0.24;

/// Radius of a foot's bar, in metres: half-inch square iron.
const BAR: f64 = 0.009;

/// Sides of a bar: forged square stock, at every level.
const BAR_SIDES: usize = 4;

/// Radius of the stem's knops, in metres.
const STEM: f64 = 0.03;

/// The stem's outline, each (share of the knop's radius, share of its height): a
/// slender rod with a knop a third and two thirds of the way up, as a smith upsets it.
const STEM_OUTLINE: [(f64, f64); 11] = [
  (0.6, 0.0),
  (0.4, 0.04),
  (0.4, 0.3),
  (1.0, 0.34),
  (0.4, 0.38),
  (0.4, 0.64),
  (1.0, 0.68),
  (0.4, 0.72),
  (0.4, 0.95),
  (0.7, 0.98),
  (0.7, 1.0),
];

/// Sides of the stem up close.
const STEM_SIDES: usize = 10;

/// Radius of the drip pan, in metres.
const PAN: f64 = 0.085;

/// The pan's outline, each (share of its radius, height in metres over its foot): a
/// shallow dish with a raised lip.
const PAN_OUTLINE: [(f64, f64); 5] = [
  (0.3, 0.0),
  (1.0, 0.018),
  (0.95, 0.024),
  (0.3, 0.012),
  (0.0, 0.012),
];

/// Radius and height of the candle, in metres: a two-inch altar candle a foot tall.
const CANDLE: (f64, f64) = (0.024, 0.3);

/// Height of the flame, in metres.
const FLAME: f64 = 0.06;

/// Colour of the candle's light. Same value as in
/// `renderer/interiors/furniture/candle.js`.
const LIGHT: [u8; 3] = [0xff, 0xc2, 0x7a];

/// Strength of the candle's light: a thick candle gives half as much again as a table
/// candle's 1.6.
const LIGHT_POWER: f64 = 2.4;

/// The room a candle stand takes.
pub(in crate::furniture) fn candle_stand_extent() -> Extent {
  Extent::round(SPREAD, PAN_HEIGHT + CANDLE.1 + FLAME + CANDLE.0)
}

/// A standing candlestick of forged iron: three splayed feet, a stem with two knops, a
/// drip pan and a thick candle burning on its pricket.
pub(in crate::furniture) fn candle_stand(kit: &mut Kit, piece: &Piece) {
  let top = PAN_HEIGHT + CANDLE.1;

  kit.light(LIGHT, LIGHT_POWER, Vec3::Y * (top + FLAME / 2.0));

  if kit.is_stand_in() {
    kit.block(
      &iron(),
      [STEM * 2.0, piece.extent().height, STEM * 2.0],
      Vec3::ZERO,
    );

    return;
  }

  for foot in 0..FEET {
    let angle = TAU * real(foot) / real(FEET);
    let out = Vec3::new(angle.cos(), 0.0, angle.sin());

    kit.leg(
      &iron(),
      out * (SPREAD - BAR),
      Vec3::Y * HUB,
      (BAR, BAR),
      BAR_SIDES,
    );
  }

  kit.turned_to(
    &iron(),
    &STEM_OUTLINE,
    (STEM, PAN_HEIGHT - HUB + STEM),
    STEM_SIDES,
    Vec3::Y * (HUB - STEM),
  );

  let pan: Vec<(f64, f64)> = PAN_OUTLINE
    .iter()
    .map(|&(share, up)| (PAN * share, up))
    .collect();

  kit.turned(&iron(), &pan, STEM_SIDES, Vec3::Y * PAN_HEIGHT);
  taper(
    kit,
    Vec3::Y * (PAN_HEIGHT + PAN_OUTLINE[3].1),
    CANDLE.0,
    CANDLE.1 - PAN_OUTLINE[3].1,
    FLAME,
  );
}

/// How many feet the stand has: three stand steady on any floor.
const FEET: usize = 3;
