//! A joined chair.

use crate::math::Vec3;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};
use super::super::piece::Piece;
use super::super::piece_extent::SEAT_HEIGHT;

/// Width of the seat, in metres: 0.44, a hip's breadth and a hand.
const WIDTH: f64 = 0.44;

/// Depth of the seat, in metres: 0.42, a thigh less the knee.
const DEPTH: f64 = 0.42;

/// Height of the back, in metres: 0.95, to the shoulder blades of a sitter.
const HEIGHT: f64 = 0.95;

/// Side of the two back posts, in metres: inch-and-three-quarter stock.
const POST: f64 = 0.045;

/// Thickness of the seat board, in metres.
const SEAT: f64 = 0.028;

/// Radius of the turned front legs at their thickest, in metres.
const LEG: f64 = 0.026;

/// The front legs' outline as the turner cuts it, each (share of the radius, share of
/// the height): a foot, a long vase, a ring and a square-ish top block under the seat.
const LEG_OUTLINE: [(f64, f64); 9] = [
  (0.7, 0.0),
  (0.85, 0.06),
  (0.6, 0.12),
  (1.0, 0.3),
  (0.62, 0.62),
  (0.95, 0.68),
  (0.6, 0.73),
  (0.9, 0.8),
  (0.9, 1.0),
];

/// Sides of a turned leg up close.
const LEG_SIDES: usize = 14;

/// Radius of the stretchers that tie the legs, in metres.
const STRETCHER: f64 = 0.014;

/// Heights of the side stretchers and of the front and back ones, in metres: staggered
/// so their mortices do not meet in a leg.
const STRETCHERS: (f64, f64) = (0.14, 0.2);

/// Sides of a stretcher up close.
const STRETCHER_SIDES: usize = 8;

/// The two rails of the back: each (height of its foot, its own height), in metres.
const BACK_RAILS: [(f64, f64); 2] = [(0.6, 0.06), (0.82, 0.1)];

/// Thickness of the back rails, in metres.
const RAIL: f64 = 0.02;

/// The room a chair takes.
pub(in crate::furniture) fn chair_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT)
}

/// A joined chair facing south: two turned front legs, two square back posts rising to
/// hold two rails, a board seat, and stretchers all round.
pub(in crate::furniture) fn chair(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let (leg_x, leg_z) = (WIDTH / 2.0 - POST / 2.0, DEPTH / 2.0 - POST / 2.0);

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [POST, HEIGHT, POST],
      Vec3::new(side * leg_x, 0.0, -leg_z),
    );
    kit.spindle(
      &dark_wood(),
      &LEG_OUTLINE,
      (LEG, SEAT_HEIGHT - SEAT),
      LEG_SIDES,
      Vec3::new(side * (WIDTH / 2.0 - LEG), 0.0, DEPTH / 2.0 - LEG),
    );
    kit.bar(
      &dark_wood(),
      Vec3::new(side * leg_x, STRETCHERS.0, -leg_z),
      Vec3::new(side * leg_x, STRETCHERS.0, leg_z),
      STRETCHER,
      STRETCHER_SIDES,
    );
  }

  for z in [-leg_z, leg_z] {
    kit.bar(
      &dark_wood(),
      Vec3::new(-leg_x, STRETCHERS.1, z),
      Vec3::new(leg_x, STRETCHERS.1, z),
      STRETCHER,
      STRETCHER_SIDES,
    );
  }

  kit.worn(
    &wood(),
    [WIDTH, SEAT, DEPTH - POST],
    Vec3::new(0.0, SEAT_HEIGHT - SEAT, POST / 2.0),
  );

  for (foot, height) in BACK_RAILS {
    kit.worn(
      &wood(),
      [WIDTH - POST * 2.0, height, RAIL],
      Vec3::new(0.0, foot, -leg_z),
    );
  }
}
