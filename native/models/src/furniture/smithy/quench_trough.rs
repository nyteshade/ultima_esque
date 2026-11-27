//! A quenching trough.

use crate::math::Vec3;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{iron, stone, water};

/// Length of the trough, in metres: three feet, to take a scythe blade.
const WIDTH: f64 = 0.95;

/// Depth of the trough from front to back, in metres.
const DEPTH: f64 = 0.45;

/// Height of the trough's rim, in metres: knee height, a short reach from the anvil.
const HEIGHT: f64 = 0.45;

/// Thickness of the trough's stone walls and floor, in metres: three inches, hollowed
/// from one block.
const WALL: f64 = 0.075;

/// How far below the rim the water stands, in metres.
const FREEBOARD: f64 = 0.06;

/// Half the thickness of the tongs' bars, in metres.
const BAR: f64 = 0.008;

/// Sides of a bar: forged square stock, at every level.
const BAR_SIDES: usize = 4;

/// How far apart the tongs' two reins lie where they rest on the rim, in metres.
const REINS: f64 = 0.04;

/// The room a quenching trough takes.
pub(in crate::furniture) fn quench_trough_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT + BAR * 2.0)
}

/// A stone trough full of water, its length along x, with a pair of tongs laid across
/// its rim.
pub(in crate::furniture) fn quench_trough(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(&stone(), [WIDTH, HEIGHT, DEPTH], Vec3::ZERO);

    return;
  }

  kit.worn(&stone(), [WIDTH, WALL, DEPTH], Vec3::ZERO);

  for side in [-1.0, 1.0] {
    kit.worn(
      &stone(),
      [WIDTH, HEIGHT - WALL, WALL],
      Vec3::new(0.0, WALL, side * (DEPTH - WALL) / 2.0),
    );
    kit.worn(
      &stone(),
      [WALL, HEIGHT - WALL, DEPTH - WALL * 2.0],
      Vec3::new(side * (WIDTH - WALL) / 2.0, WALL, 0.0),
    );
  }

  kit.block(
    &water(),
    [
      WIDTH - WALL * 2.0,
      HEIGHT - WALL - FREEBOARD,
      DEPTH - WALL * 2.0,
    ],
    Vec3::Y * WALL,
  );

  if kit.shows(REINS) {
    for side in [-1.0, 1.0] {
      kit.bar(
        &iron(),
        Vec3::new(WIDTH * TONGS_AT, HEIGHT + BAR, -DEPTH / 2.0 + BAR),
        Vec3::new(
          WIDTH * TONGS_AT + side * REINS / 2.0,
          HEIGHT + BAR,
          DEPTH / 2.0 - BAR,
        ),
        BAR,
        BAR_SIDES,
      );
    }
  }
}

/// Where along the trough the tongs lie, as a share of its length from its middle.
const TONGS_AT: f64 = 0.25;
