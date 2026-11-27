//! A backless bench.

use crate::math::Vec3;

use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{BENCH_DEPTH, SEAT_HEIGHT};

/// Thickness of the seat plank, in metres: an inch-and-a-half board.
const SEAT_THICKNESS: f64 = 0.04;

/// Thickness of the two board legs, in metres.
const LEG_THICKNESS: f64 = 0.04;

/// How far in from each end a leg stands, in metres. Same value as the bench in
/// `renderer/interiors/furniture/bench.js`.
const LEG_INSET: f64 = 0.2;

/// How much narrower than the seat the legs are, in metres, so the seat overhangs.
const LEG_SETBACK: f64 = 0.04;

/// The rail under the seat that joins the legs: its width and height, in metres.
const RAIL: (f64, f64) = (0.03, 0.09);

/// Width of the notch cut in the foot of each board leg, in metres, leaving two feet.
const NOTCH_WIDTH: f64 = 0.1;

/// Height of that notch, in metres.
const NOTCH_HEIGHT: f64 = 0.08;

/// A bench `width` metres long with its seat at [`SEAT_HEIGHT`].
pub(in crate::furniture) fn bench(kit: &mut Kit, piece: &Piece, width: f64) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let under = SEAT_HEIGHT - SEAT_THICKNESS;
  let leg_depth = BENCH_DEPTH - LEG_SETBACK;
  let leg_x = (width / 2.0 - LEG_INSET).max(LEG_THICKNESS);

  kit.worn(
    &wood(),
    [width, SEAT_THICKNESS, BENCH_DEPTH],
    Vec3::new(0.0, under, 0.0),
  );

  for end in [-1.0, 1.0] {
    let x = end * leg_x;

    if kit.shows(NOTCH_WIDTH) {
      // A board leg with a notch in its foot: two feet under one board.
      let foot = (leg_depth - NOTCH_WIDTH) / 2.0;

      for side in [-1.0, 1.0] {
        let z = side * (NOTCH_WIDTH + foot) / 2.0;

        kit.worn(
          &dark_wood(),
          [LEG_THICKNESS, NOTCH_HEIGHT, foot],
          Vec3::new(x, 0.0, z),
        );
      }

      kit.worn(
        &dark_wood(),
        [LEG_THICKNESS, under - NOTCH_HEIGHT, leg_depth],
        Vec3::new(x, NOTCH_HEIGHT, 0.0),
      );
    } else {
      kit.block(
        &dark_wood(),
        [LEG_THICKNESS, under, leg_depth],
        Vec3::new(x, 0.0, 0.0),
      );
    }
  }

  // The joints are drawn only up close: a tenon's end is two inches of darker wood,
  // and from across a room it is a speck that comes and goes.
  // The rail runs through both legs and is held by a wedge driven through its tusk.
  let tusk = if kit.detail.is_near() { TUSK } else { 0.0 };

  kit.worn(
    &dark_wood(),
    [leg_x * 2.0 + LEG_THICKNESS + tusk * 2.0, RAIL.1, RAIL.0],
    Vec3::new(0.0, under - RAIL.1, 0.0),
  );

  if tusk > 0.0 {
    for end in [-1.0, 1.0] {
      let x = end * (leg_x + LEG_THICKNESS / 2.0 + WEDGE.0 / 2.0);

      kit.worn(
        &wood(),
        [WEDGE.0, RAIL.1 + WEDGE.1 * 2.0, WEDGE.0],
        Vec3::new(x, under - RAIL.1 - WEDGE.1, 0.0),
      );

      // The legs' two tenons come up through the seat, their end grain showing.
      for side in [-1.0, 1.0] {
        kit.block(
          &dark_wood(),
          [LEG_THICKNESS, END_GRAIN, TENON],
          Vec3::new(end * leg_x, SEAT_HEIGHT, side * leg_depth / 4.0),
        );
      }
    }
  }
}

/// How far the rail's tusk stands out beyond each leg, in metres, kept inside the
/// seat's overhang.
const TUSK: f64 = 0.07;

/// The wedge through each tusk: its thickness, and how far it stands above and below
/// the rail, in metres.
const WEDGE: (f64, f64) = (0.02, 0.025);

/// Width of each of a leg's two tenons where it shows in the seat, in metres.
const TENON: f64 = 0.06;

/// How far a tenon's end grain stands proud of the seat, in metres: under a
/// millimetre, as a seat that has shrunk across its grain leaves it. The seat itself
/// is the same board at every level, so its edge never moves.
const END_GRAIN: f64 = 0.0008;
