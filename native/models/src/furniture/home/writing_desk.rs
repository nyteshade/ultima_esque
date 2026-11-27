//! A writing desk with its stool.

use crate::math::{Frame, Vec3};

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, earthenware, linen, plain, wood};
use super::super::piece::Piece;
use super::super::piece_extent::STOOL_RADIUS;
use super::stool::stool;

/// Width of the desk, in metres: three feet, a ledger open and an inkstand beside it.
const WIDTH: f64 = 0.95;

/// Depth of the desk's sloped top, in metres.
const DESK_DEPTH: f64 = 0.58;

/// Height of the desk's front edge, in metres: 0.76, a table's height at the writer's
/// forearms.
const FRONT_HEIGHT: f64 = 0.76;

/// How steeply the top slopes up away from the writer, in radians: 16°, the slope of a
/// medieval scriptorium desk eased for a clerk's ledger.
const SLOPE: f64 = 0.28;

/// Thickness of the desk's boards, in metres.
const BOARD: f64 = 0.025;

/// Side of the four legs, in metres.
const LEG: f64 = 0.055;

/// Height of the stretcher that ties the legs at each end, in metres: a foot rest.
const STRETCHER: f64 = 0.16;

/// The ledger lying open on the slope: its width, thickness and depth, in metres.
const LEDGER: [f64; 3] = [0.42, 0.03, 0.3];

/// Colour of the ledger's leather binding, seen at its edges.
const BINDING: [u8; 3] = [0x5a, 0x2f, 0x24];

/// Radius and height of the inkpot, in metres.
const INKPOT: (f64, f64) = (0.03, 0.05);

/// Sides of the inkpot up close.
const INKPOT_SIDES: usize = 10;

/// Length of the quill standing in the inkpot, in metres: a goose's flight feather.
const QUILL: f64 = 0.24;

/// Sides of the quill's shaft.
const QUILL_SIDES: usize = 4;

/// How far in front of the desk the stool's middle stands, in metres.
const STOOL_OUT: f64 = 0.12;

/// Depth of the whole piece, in metres: the desk and the stool half drawn out.
const DEPTH: f64 = DESK_DEPTH + STOOL_OUT + STOOL_RADIUS;

/// How far the slope rises over its run, in metres: the tangent of [`SLOPE`] (0.2876)
/// times the 0.47 m the slope runs from the front edge to the flat at the back.
const SLOPE_RISE: f64 = 0.135;

/// Height of the back edge of the top, in metres.
const BACK_HEIGHT: f64 = FRONT_HEIGHT + SLOPE_RISE;

/// The room a writing desk and its stool take.
pub(in crate::furniture) fn writing_desk_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, BACK_HEIGHT + QUILL)
}

/// A writing desk with its back to the north and its stool to the south: a sloped top
/// on four legs with a ledge at its foot, an open ledger, an inkpot with a quill on
/// the flat at the back, and a three-legged stool half drawn out.
pub(in crate::furniture) fn writing_desk(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let back = -DEPTH / 2.0;
  let front = back + DESK_DEPTH;
  let (leg_x, flat) = ((WIDTH - LEG) / 2.0, LEG * 2.0);

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [LEG, BACK_HEIGHT - BOARD, LEG],
      Vec3::new(side * leg_x, 0.0, back + LEG / 2.0),
    );
    kit.worn(
      &dark_wood(),
      [LEG, FRONT_HEIGHT - BOARD, LEG],
      Vec3::new(side * leg_x, 0.0, front - LEG / 2.0),
    );
    kit.worn(
      &dark_wood(),
      [BOARD, LEG, DESK_DEPTH - LEG * 2.0],
      Vec3::new(side * leg_x, STRETCHER, back + DESK_DEPTH / 2.0),
    );
  }

  // The flat at the back for the inkstand, then the slope down to the writer.
  kit.worn(
    &wood(),
    [WIDTH, BOARD, flat],
    Vec3::new(0.0, BACK_HEIGHT - BOARD, back + flat / 2.0),
  );

  let run = DESK_DEPTH - flat;
  let slope = Frame::IDENTITY
    .moved(Vec3::Z * (-run / SLOPE.cos() / 2.0))
    .turned_about(Vec3::X, SLOPE)
    .moved(Vec3::new(0.0, FRONT_HEIGHT - BOARD, front));

  kit.within(&slope, |kit| {
    let length = run / SLOPE.cos();

    kit.worn(&wood(), [WIDTH, BOARD, length], Vec3::ZERO);
    kit.worn(
      &dark_wood(),
      [WIDTH, BOARD, BOARD],
      Vec3::new(0.0, BOARD, (length - BOARD) / 2.0),
    );

    if kit.shows(LEDGER[0] / 2.0) {
      kit.worn(
        &plain(BINDING),
        LEDGER,
        Vec3::new(0.0, BOARD, (length - LEDGER[2]) / 2.0 - BOARD * 2.0),
      );

      for side in [-1.0, 1.0] {
        kit.block(
          &linen(),
          [LEDGER[0] / 2.0 - BOARD, PAGES, LEDGER[2] - BOARD],
          Vec3::new(
            side * LEDGER[0] / 4.0,
            BOARD + LEDGER[1],
            (length - LEDGER[2]) / 2.0 - BOARD * 2.0,
          ),
        );
      }
    }
  });

  // The inkpot and its quill are kept at every level that builds the desk: the quill
  // is the tallest thing on it, and left out, the desk's outline dropped by a fifth.
  let pot = Vec3::new(WIDTH * INKPOT_AT, BACK_HEIGHT, back + flat / 2.0);

  kit.turned(
    &earthenware(),
    &[
      (INKPOT.0, 0.0),
      (INKPOT.0, INKPOT.1 * NECK),
      (INKPOT.0 / 2.0, INKPOT.1),
    ],
    INKPOT_SIDES,
    pot,
  );
  kit.rod(
    &linen(),
    pot + Vec3::Y * (INKPOT.1 / 2.0),
    pot + Vec3::new(QUILL * QUILL_LEAN, QUILL * (1.0 - QUILL_LEAN), 0.0),
    (QUILL_RADII.0, QUILL_RADII.1),
    QUILL_SIDES,
  );

  let seat = Frame::at(Vec3::new(0.0, 0.0, DEPTH / 2.0 - STOOL_RADIUS));

  kit.within(&seat, |kit| stool(kit, piece));
}

/// Thickness of the open pages over the binding, in metres.
const PAGES: f64 = 0.012;

/// Where the inkpot stands along the back flat, as a share of the desk's width from
/// its middle: at the writer's right hand.
const INKPOT_AT: f64 = 0.32;

/// How far up the inkpot its shoulder is, as a share of its height.
const NECK: f64 = 0.7;

/// How far the quill leans from upright, as a share of its length carried sideways.
const QUILL_LEAN: f64 = 0.3;

/// Radius of the quill at its nib and at the tip of its vane, in metres.
const QUILL_RADII: (f64, f64) = (0.003, 0.009);
