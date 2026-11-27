//! A stone altar with a glowing crystal over it.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::lathe;

use super::super::form::{draped, rounded_block};
use super::super::kit::Kit;
use super::super::palette::{cloth, gold, linen, stone_of};
use super::super::piece_extent::{ALTAR_DEPTH, ALTAR_HEIGHT, ALTAR_WIDTH};
use super::super::wares::{taper, taper_light};

/// Colour of the altar's stone. Same value as the altar in
/// `renderer/interiors/furniture/altar.js`.
const PALE_STONE: [u8; 3] = [0xd9, 0xd6, 0xcc];

/// Colour of the crystal and of its light. Same value as `glow` in altar.js.
const GLOW: [u8; 3] = [0x7f, 0xe9, 0xff];

/// Strength of the crystal's light. Same value as in altar.js.
const LIGHT_POWER: f64 = 10.0;

/// Height of the step the altar stands on, in metres.
const STEP: f64 = 0.1;

/// Height of the altar's table, in metres. Same value as the altar block in altar.js.
const TABLE: f64 = 1.0;

/// Thickness of the slab on top, in metres.
const SLAB: f64 = 0.1;

/// How far the body is set in under the slab and inside the step, in metres.
const SET_IN: f64 = 0.12;

/// How far the frontal hangs off the face of the altar's base, in metres.
const PILASTER: f64 = 0.03;

/// Width of the fair linen laid along the mensa, front to back, in metres.
const RUNNER: f64 = 0.62;

/// Thickness of the runner, in metres.
const RUNNER_THICKNESS: f64 = 0.008;

/// Radius of the crystal, in metres. Same value as in altar.js.
const CRYSTAL_RADIUS: f64 = 0.3;

/// Sides of the crystal: six, as quartz grows.
const CRYSTAL_SIDES: usize = 6;

/// How far above the slab the crystal's lower point hangs, in metres.
const HOVER: f64 = 0.2;

/// How much brighter than its colour the crystal is painted: it is a light.
const CRYSTAL_GAIN: f64 = 1.4;

/// An altar on a step: a base of coursed pale stone under a slab with a rolled edge, a
/// cloth frontal with two gold bands, a fair linen over it, two gilt candlesticks, and
/// a six-sided crystal hanging in the air above, giving light.
pub(in crate::furniture) fn altar(kit: &mut Kit) {
  let pale = stone_of(PALE_STONE);
  let crystal_foot = TABLE + HOVER;
  let crystal_height = ALTAR_HEIGHT - crystal_foot;

  kit.light(
    GLOW,
    LIGHT_POWER,
    [0.0; 2],
    Vec3::Y * (crystal_foot + crystal_height / 2.0),
  );

  for side in [-1.0, 1.0] {
    taper_light(
      kit,
      (stick_at(side) + Vec3::Y * STICK.1, CANDLE.0, CANDLE.1),
      CANDLE.0 * FLAME,
      (CANDLE_LIGHT, CANDLE_POWER),
    );
  }

  if kit.is_stand_in() {
    kit.block(&pale, [ALTAR_WIDTH, TABLE, ALTAR_DEPTH], Vec3::ZERO);

    return;
  }

  let (body_width, body_depth) = (ALTAR_WIDTH - SET_IN * 2.0, ALTAR_DEPTH - SET_IN * 2.0);

  kit.worn(&pale, [ALTAR_WIDTH, STEP, ALTAR_DEPTH], Vec3::ZERO);
  kit.coursed(
    &pale,
    [body_width, TABLE - SLAB - STEP, body_depth],
    Vec3::Y * STEP,
    STONE,
    SEED,
  );

  // The mensa: one slab, its edge worked to a roll.
  let mensa = [ALTAR_WIDTH - SET_IN, SLAB, ALTAR_DEPTH - SET_IN];
  let (shape, shading) = if kit.shows(ROLL) {
    (
      rounded_block(mensa, ROLL, kit.detail.bands(ROLL_STEPS)),
      Shading::Round,
    )
  } else {
    (
      crate::shape::block(mensa[0], mensa[1], mensa[2]),
      Shading::Flat,
    )
  };

  kit.solid(shape.moved(Vec3::Y * (TABLE - SLAB)), &pale, shading);

  if kit.shows(TABLE / 4.0) {
    // The frontal: a stiff cloth hung before the altar, with two bands of gold.
    let front = body_depth / 2.0 + PILASTER / 2.0;
    let drop = TABLE - SLAB - STEP - PILASTER;

    kit.block(
      &cloth(FRONTAL),
      [body_width, drop, PILASTER],
      Vec3::new(0.0, STEP + PILASTER, front),
    );

    for side in [-1.0, 1.0] {
      kit.block(
        &gold().on(Surface::Cloth),
        [ORPHREY, drop, PILASTER],
        Vec3::new(
          side * body_width * ORPHREYS_AT,
          STEP + PILASTER,
          front + PILASTER / 4.0,
        ),
      );
    }

    // The fair linen: over the mensa and down each end.
    let half = mensa[0] / 2.0 + RUNNER_THICKNESS;
    let over = draped(kit.detail.bands(LINEN_SQUARES).max(4), 1, |u, v| {
      let along = (u * 2.0 - 1.0) * (half + LINEN_FALL);
      let down = (along.abs() - half).max(0.0);

      Vec3::new(
        along.clamp(-half, half),
        TABLE + RUNNER_THICKNESS - down,
        (v - 0.5) * RUNNER,
      )
    });

    kit.sheet(over, &linen(), Shading::Flat);

    for side in [-1.0, 1.0] {
      if !kit.shows(STEP) {
        break;
      }

      let at = stick_at(side);

      kit.turned_to(&gold(), &STICK_OUTLINE, STICK, STICK_SIDES, at);
      taper(kit, at + Vec3::Y * STICK.1, CANDLE.0, CANDLE.1);
    }
  }

  let crystal: Vec<(f64, f64)> = CRYSTAL
    .iter()
    .map(|&(out, up)| (out * CRYSTAL_RADIUS, up * crystal_height))
    .collect();

  kit.solid(
    lathe(&crystal, CRYSTAL_SIDES).moved(Vec3::Y * crystal_foot),
    &Paint::new(GLOW, Surface::Glow).toned(CRYSTAL_GAIN),
    Shading::Flat,
  );
}

/// The crystal's outline as (share of its radius, share of its height): a point, a
/// girdle below the middle, a shoulder and a point.
const CRYSTAL: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.38), (0.85, 0.7), (0.0, 1.0)];

/// The stones the altar's base is laid of: their length and course height, in metres.
const STONE: (f64, f64) = (0.4, 0.2);

/// The seed of the masonry. Any fixed number serves.
const SEED: u32 = 0x61_6c74;

/// How round the mensa's edge is worked, in metres.
const ROLL: f64 = 0.025;

/// How many strips the mensa's roll is rounded in, up close.
const ROLL_STEPS: usize = 3;

/// Colour of the frontal: the deep red of a feast day.
const FRONTAL: [u8; 3] = [0x7a, 0x1f, 0x24];

/// Width of each gold band on the frontal, in metres.
const ORPHREY: f64 = 0.09;

/// Where the two gold bands hang, as a share of the body's width from its middle.
const ORPHREYS_AT: f64 = 0.3;

/// How far the fair linen hangs down each end of the mensa, in metres.
const LINEN_FALL: f64 = 0.3;

/// Strips the fair linen is cut into along the altar, up close.
const LINEN_SQUARES: usize = 8;

/// Where the two candlesticks stand, as a share of the mensa's width from its middle.
const STICKS_AT: f64 = 0.36;

/// How far back of the middle the candlesticks stand, as a share of the mensa's depth.
const STICKS_BACK: f64 = 0.25;

/// A candlestick: the radius of its foot and its height, in metres.
const STICK: (f64, f64) = (0.07, 0.28);

/// A candlestick's outline, each (share of its foot's radius, share of its height): a
/// spreading foot, a stem with a knop, and a pan.
const STICK_OUTLINE: [(f64, f64); 8] = [
  (1.0, 0.0),
  (0.9, 0.06),
  (0.3, 0.18),
  (0.22, 0.45),
  (0.45, 0.52),
  (0.22, 0.6),
  (0.2, 0.92),
  (0.6, 1.0),
];

/// Sides of a candlestick up close.
const STICK_SIDES: usize = 12;

/// The candle on each stick: its radius and height, in metres.
const CANDLE: (f64, f64) = (0.016, 0.3);

/// Height of a candle's flame, in candle radii.
const FLAME: f64 = 3.0;

/// Colour of a candle's light. Same value as in `renderer/interiors/furniture/candle.js`.
const CANDLE_LIGHT: [u8; 3] = [0xff, 0xc2, 0x7a];

/// Strength of a candle's light: a table candle's 1.6, as in candle.js. (The browser
/// version's altar candles gave none.)
const CANDLE_POWER: f64 = 1.6;

/// Where the candlestick on `side` (-1 west, 1 east) stands on the mensa, in metres.
fn stick_at(side: f64) -> Vec3 {
  let mensa = [ALTAR_WIDTH - SET_IN, ALTAR_DEPTH - SET_IN];

  Vec3::new(side * mensa[0] * STICKS_AT, TABLE, -mensa[1] * STICKS_BACK)
}
