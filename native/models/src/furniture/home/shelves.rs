//! A set of shelves with goods on them.

use crate::math::Vec3;

use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, plain, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{SHELVES_DEPTH, SHELVES_HEIGHT, SHELVES_WIDTH};

/// Thickness of the two uprights, in metres. Same value as in
/// `renderer/interiors/furniture/shelves.js`, near enough.
const UPRIGHT: f64 = 0.05;

/// Thickness of a shelf board, in metres.
const BOARD: f64 = 0.03;

/// Thickness of the back boards, in metres.
const BACK: f64 = 0.015;

/// Height of the top of each shelf, in metres. Same values as in shelves.js, the top
/// one lowered to end flush with the uprights.
const SHELVES_AT: [f64; 4] = [0.5, 1.0, 1.5, SHELVES_HEIGHT];

/// Colours of the goods. Same values as `wares` in shelves.js.
const WARES: [[u8; 3]; 6] = [
  [0xb5, 0x65, 0x2e],
  [0xd8, 0xc9, 0xa3],
  [0x6a, 0x7f, 0x5a],
  [0x8a, 0x3b, 0x34],
  [0xc9, 0xa2, 0x4a],
  [0x5a, 0x6f, 0x8a],
];

/// Where the four things on each shelf stand, in metres east of the middle. Same values
/// as in shelves.js.
const SLOTS: [f64; 4] = [-0.5, -0.17, 0.17, 0.5];

/// Radius of a jar at its belly, in metres.
const JAR_RADIUS: f64 = 0.085;

/// Height of the shortest jar, in metres.
const JAR_HEIGHT: f64 = 0.18;

/// How much taller each of the three sizes of jar is than the last, in metres. Same
/// proportion as the steps of the goods in shelves.js.
const JAR_STEP: f64 = 0.06;

/// Sides of a jar up close.
const JAR_SIDES: usize = 10;

/// A folded cloth: width, height and depth, in metres.
const BOLT: [f64; 3] = [0.24, 0.05, 0.2];

/// How many folds are stacked in a pile of cloth.
const FOLDS: usize = 3;

/// A set of shelves with its back to the north and its open side to the south: two
/// uprights, four shelves and a boarded back, with jars, bowls and folded cloth.
pub(in crate::furniture) fn shelves(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let inner = SHELVES_WIDTH - UPRIGHT * 2.0;

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [UPRIGHT, SHELVES_HEIGHT, SHELVES_DEPTH],
      Vec3::new(side * (SHELVES_WIDTH - UPRIGHT) / 2.0, 0.0, 0.0),
    );
  }

  kit.block(
    &dark_wood().toned(BACK_TONE),
    [inner, SHELVES_HEIGHT - BOARD, BACK],
    Vec3::new(0.0, 0.0, -SHELVES_DEPTH / 2.0 + BACK / 2.0),
  );

  for (row, top) in SHELVES_AT.into_iter().enumerate() {
    kit.worn(
      &wood(),
      [inner, BOARD, SHELVES_DEPTH - BACK],
      Vec3::new(0.0, top - BOARD, BACK / 2.0),
    );

    // The top board is the case's lid; goods stand on the three below it.
    if row + 1 == SHELVES_AT.len() || !kit.shows(JAR_RADIUS) {
      continue;
    }

    for (slot, x) in SLOTS.into_iter().enumerate() {
      let kind = (slot + row) % KINDS;
      let color = WARES[(slot + row * 2) % WARES.len()];
      let at = Vec3::new(x, top, BACK);

      match kind {
        0 => jar(
          kit,
          color,
          JAR_HEIGHT + JAR_STEP * crate::number::real((slot + row * 2) % KINDS),
          at,
        ),
        1 => bowl(kit, color, at),
        _ => {
          for fold in 0..FOLDS {
            kit.worn(
              &cloth(WARES[(slot + row + fold) % WARES.len()]),
              BOLT,
              at + Vec3::Y * (BOLT[1] * crate::number::real(fold)),
            );
          }
        }
      }
    }
  }
}

/// How many kinds of goods there are: jars, bowls and cloth.
const KINDS: usize = 3;

/// How much darker the back boards are than the uprights: they are in the case's shadow.
const BACK_TONE: f64 = 0.8;

/// A stoppered jar of a colour, `height` metres tall, standing at `at`.
fn jar(kit: &mut Kit, color: [u8; 3], height: f64, at: Vec3) {
  kit.turned_to(
    &plain(color),
    &JAR_OUTLINE,
    (JAR_RADIUS, height),
    JAR_SIDES,
    at,
  );
}

/// A shallow bowl of a colour, standing at `at`.
fn bowl(kit: &mut Kit, color: [u8; 3], at: Vec3) {
  kit.turned_to(
    &plain(color),
    &BOWL_OUTLINE,
    (JAR_RADIUS * BOWL_SIZE.0, JAR_HEIGHT * BOWL_SIZE.1),
    JAR_SIDES,
    at,
  );
}

/// A jar's outline as (share of its radius, share of its height): belly, shoulder, neck
/// and a stopper.
const JAR_OUTLINE: [(f64, f64); 6] = [
  (0.7, 0.0),
  (1.0, 0.35),
  (0.85, 0.75),
  (0.5, 0.86),
  (0.58, 0.92),
  (0.4, 1.0),
];

/// A bowl's outline as (share of its radius, share of its height): a foot, a flaring
/// side and a hollow.
const BOWL_OUTLINE: [(f64, f64); 5] = [(0.45, 0.0), (1.0, 1.0), (0.9, 1.0), (0.4, 0.3), (0.0, 0.3)];

/// How wide and how tall a bowl is beside the shortest jar.
const BOWL_SIZE: (f64, f64) = (1.3, 0.45);
