//! The offering left at the shrine: a bronze bowl of fruit and a garland of bay.

use std::f64::consts::TAU;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;
use crate::shape::lathe;

use super::kit::{Chance, Kit};

/// The offering bowl: its radius and its height, in metres.
const OFFERING: (f64, f64) = (0.16, 0.07);

/// Colour of the bowl: old bronze.
const BRONZE: [u8; 3] = [0x7a, 0x5c, 0x30];

/// How many fruits lie in the bowl, and the radius of one, in metres.
const FRUIT: (usize, f64) = (6, 0.04);

/// Colours of the fruit.
const FRUIT_COLORS: [[u8; 3]; 3] = [[0xb5, 0x48, 0x3a], [0xd9, 0xa4, 0x41], [0x7f, 0xae, 0x4c]];

/// How many leaves the garland at the obelisk's foot has up close, and a leaf's
/// length in metres.
const GARLAND: (usize, f64) = (420, 0.07);

/// Colour of the garland: bay.
const GARLAND_GREEN: [u8; 3] = [0x4a, 0x6e, 0x38];

/// Seed of the fruit and the garland. Any fixed number serves.
const SEED: u32 = 3_109;

/// Adds the offering: the bowl just inside `edge` (the middle of the south edge of
/// the plinth's top), and the garland laid on the floor at height `floor` round a
/// plinth `plinth` metres square.
pub(super) fn offering(kit: &mut Kit, edge: Vec3, floor: f64, plinth: f64) {
  // The offering: a bowl of fruit set on the plinth's south edge, and a garland.
  let at = edge - Vec3::Z * OFFERING.0;
  let mut chance = Chance::new(SEED, 0);

  kit.add(
    &lathe(
      &[
        (0.05, 0.0),
        (0.07, 0.02),
        (OFFERING.0, OFFERING.1),
        (OFFERING.0 - 0.015, OFFERING.1),
        (0.04, 0.03),
        (0.0, 0.03),
      ],
      kit.sides(16),
    )
    .moved(at),
    &Paint::new(BRONZE, Surface::Metal),
    Shading::Soft,
  );

  for fruit in 0..FRUIT.0 {
    let turn = TAU * real(fruit) / real(FRUIT.0);
    let out = if fruit == 0 { 0.0 } else { OFFERING.0 * 0.5 };

    kit.rock(
      FRUIT.1,
      1,
      0.1,
      chance.seed(),
      &Frame::at(
        at + Vec3::new(
          turn.cos() * out,
          OFFERING.1 + FRUIT.1 * 0.3,
          turn.sin() * out,
        ),
      ),
      &Paint::new(FRUIT_COLORS[fruit % FRUIT_COLORS.len()], Surface::Plain),
    );
  }

  kit.leaves(
    GARLAND.0,
    (GARLAND.1, GARLAND.1 * 0.7),
    |chance| {
      // Laid round the plinth's foot.
      let turn = chance.angle();
      let out = plinth * 0.62 + chance.about(0.06);

      (
        Vec3::new(
          turn.cos() * out,
          floor + 0.03 + chance.unit() * 0.06,
          turn.sin() * out,
        ),
        Vec3::Y,
      )
    },
    &Paint::new(GARLAND_GREEN, Surface::Leaf),
    SEED,
  );
}
