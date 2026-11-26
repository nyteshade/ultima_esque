//! A stone altar with a glowing crystal over it.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::lathe;

use super::super::kit::Kit;
use super::super::palette::{linen, stone_of};
use super::super::piece_extent::{ALTAR_DEPTH, ALTAR_HEIGHT, ALTAR_WIDTH};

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

/// How far the pilasters at the body's corners stand proud of it, in metres.
const PILASTER: f64 = 0.03;

/// Width of a pilaster, in metres.
const PILASTER_WIDTH: f64 = 0.14;

/// Width of the cloth runner laid across the slab, in metres.
const RUNNER: f64 = 0.5;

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

/// An altar of pale stone on a step, with a cloth runner over it and a six-sided crystal
/// hanging in the air above, giving light.
pub(in crate::furniture) fn altar(kit: &mut Kit) {
  let pale = stone_of(PALE_STONE);
  let crystal_foot = TABLE + HOVER;
  let crystal_height = ALTAR_HEIGHT - crystal_foot;

  kit.light(
    GLOW,
    LIGHT_POWER,
    Vec3::Y * (crystal_foot + crystal_height / 2.0),
  );

  if kit.is_stand_in() {
    kit.block(&pale, [ALTAR_WIDTH, TABLE, ALTAR_DEPTH], Vec3::ZERO);

    return;
  }

  let (body_width, body_depth) = (ALTAR_WIDTH - SET_IN * 2.0, ALTAR_DEPTH - SET_IN * 2.0);

  kit.worn(&pale, [ALTAR_WIDTH, STEP, ALTAR_DEPTH], Vec3::ZERO);
  kit.worn(
    &pale,
    [body_width, TABLE - SLAB - STEP, body_depth],
    Vec3::Y * STEP,
  );
  kit.worn(
    &pale,
    [ALTAR_WIDTH - SET_IN, SLAB, ALTAR_DEPTH - SET_IN],
    Vec3::Y * (TABLE - SLAB),
  );

  if kit.shows(PILASTER) {
    for x in [-1.0, 1.0] {
      for z in [-1.0, 1.0] {
        kit.worn(
          &pale,
          [PILASTER_WIDTH, TABLE - SLAB - STEP, PILASTER_WIDTH],
          Vec3::new(
            x * (body_width / 2.0 + PILASTER - PILASTER_WIDTH / 2.0),
            STEP,
            z * (body_depth / 2.0 + PILASTER - PILASTER_WIDTH / 2.0),
          ),
        );
      }
    }

    kit.block(
      &linen(),
      [RUNNER, RUNNER_THICKNESS, ALTAR_DEPTH - SET_IN],
      Vec3::Y * TABLE,
    );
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
