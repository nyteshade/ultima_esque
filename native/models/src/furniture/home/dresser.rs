//! A dresser: a board on legs with a pot shelf under it and a rack of plates over it.

use crate::math::Vec3;
use crate::number::{nearest, real};

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, earthenware, mixed, pale_wood, pewter, wood};
use super::super::piece::Piece;
use super::super::wares::{PLATE_RADIUS, bowl, jug, mug, plate_on_edge};

/// Width of the dresser, in metres: four and a half feet.
const WIDTH: f64 = 1.4;

/// Depth of the dresser's board, in metres: a foot and a half, to dress a joint on.
const DEPTH: f64 = 0.46;

/// Height of the dresser to the top of its rack, in metres: the top shelf at a reach.
const HEIGHT: f64 = 1.9;

/// Height of the board, in metres: 0.86, a working height for standing at.
const BOARD_HEIGHT: f64 = 0.86;

/// Thickness of the board, in metres.
const BOARD: f64 = 0.04;

/// Width of one plank of the board and of the back, in metres.
const PLANK: f64 = 0.18;

/// Side of the four legs, in metres.
const LEG: f64 = 0.06;

/// Height of the frieze under the board, with its two drawers, in metres.
const FRIEZE: f64 = 0.14;

/// Height of the pot shelf above the floor, in metres.
const POT_SHELF: f64 = 0.14;

/// Thickness of the shelves and the rack's sides, in metres.
const SHELF: f64 = 0.022;

/// Depth of the rack's shelves, in metres: a plate's thickness leant back, and a mug.
const RACK_DEPTH: f64 = 0.18;

/// Heights of the rack's two shelves above the board, in metres: a plate on edge and a
/// hand to lift it out.
const RACK_SHELVES: [f64; 2] = [0.32, 0.66];

/// How far apart the plates stand along a shelf, in metres.
const PLATE_PITCH: f64 = 0.27;

/// How far forward of the back a plate's rim stands on its shelf, in metres.
const PLATE_FOOT: f64 = 0.07;

/// How far a plate leans back, in radians: until its upper rim meets the back.
const PLATE_LEAN: f64 = 0.3;

/// Radius of a drawer's knob, in metres.
const KNOB: f64 = 0.016;

/// Sides of a knob up close.
const KNOB_SIDES: usize = 8;

/// The room a dresser takes.
pub(in crate::furniture) fn dresser_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT)
}

/// A dresser with its back to the north: a plank board on four legs over a frieze of
/// two drawers and a pot shelf, and over it a boarded rack whose shelves carry plates
/// on edge, with jugs, bowls and mugs standing below them.
pub(in crate::furniture) fn dresser(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let under = BOARD_HEIGHT - BOARD;
  let (leg_x, leg_z) = ((WIDTH - LEG) / 2.0, (DEPTH - LEG) / 2.0);

  for side in [-1.0, 1.0] {
    for end in [-1.0, 1.0] {
      kit.worn(
        &dark_wood(),
        [LEG, under, LEG],
        Vec3::new(side * leg_x, 0.0, end * leg_z),
      );
    }

    kit.worn(
      &dark_wood(),
      [SHELF, FRIEZE, DEPTH - LEG * 2.0],
      Vec3::new(side * leg_x, under - FRIEZE, 0.0),
    );
  }

  kit.planks(
    &pale_wood(),
    [WIDTH, BOARD, DEPTH],
    Vec3::Y * under,
    Across::Z,
    PLANK,
  );
  kit.worn(
    &dark_wood(),
    [WIDTH - LEG * 2.0, FRIEZE, SHELF],
    Vec3::new(0.0, under - FRIEZE, -leg_z),
  );
  // Two drawer fronts, side by side, each with a knob.
  kit.planks(
    &wood(),
    [WIDTH - LEG * 2.0, FRIEZE, SHELF],
    Vec3::new(0.0, under - FRIEZE, leg_z),
    Across::X,
    (WIDTH - LEG * 2.0) / 2.0,
  );

  if kit.shows(KNOB * 2.0) {
    for side in [-1.0, 1.0] {
      let from = Vec3::new(
        side * (WIDTH - LEG * 2.0) / 4.0,
        under - FRIEZE / 2.0,
        leg_z + SHELF / 2.0,
      );

      kit.rod(
        &dark_wood(),
        from,
        from + Vec3::Z * (LEG / 2.0 - SHELF / 2.0),
        (KNOB / 2.0, KNOB),
        KNOB_SIDES,
      );
    }
  }

  kit.planks(
    &wood(),
    [WIDTH - LEG, SHELF, DEPTH - LEG],
    Vec3::Y * POT_SHELF,
    Across::Z,
    PLANK,
  );

  for (at, share) in POTS_AT.into_iter().enumerate() {
    let on = Vec3::new(share * WIDTH, POT_SHELF + SHELF, 0.0);

    kit.within(
      &crate::math::Frame::IDENTITY
        .scaled(Vec3::new(POT, POT, POT))
        .moved(on),
      |kit| {
        if at == 1 {
          bowl(kit, &earthenware(), Vec3::ZERO);
        } else {
          jug(kit, &earthenware(), Vec3::ZERO);
        }
      },
    );
  }

  rack(kit);
}

/// Where the three storage pots stand along the pot shelf, as shares of the dresser's
/// width from its middle.
const POTS_AT: [f64; 3] = [-0.3, 0.0, 0.3];

/// Where the vessels stand along the board, as shares of the dresser's width from its
/// middle: unevenly, as things are put down.
const WARES_AT: [f64; 5] = [-0.36, -0.2, 0.04, 0.21, 0.37];

/// How many times larger than a table jug the storage pots on the pot shelf are.
const POT: f64 = 1.6;

/// The rack over the board: two sides, a boarded back, two shelves and a top, with the
/// plates and vessels it carries.
fn rack(kit: &mut Kit) {
  let back = -DEPTH / 2.0;
  let rack_height = HEIGHT - BOARD_HEIGHT;
  let inner = WIDTH - SHELF * 2.0;
  let shelf_z = back + RACK_DEPTH / 2.0;

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [SHELF, rack_height - SHELF, RACK_DEPTH],
      Vec3::new(side * (WIDTH - SHELF) / 2.0, BOARD_HEIGHT, shelf_z),
    );
  }

  kit.planks(
    &wood(),
    [inner, rack_height - SHELF, SHELF / 2.0],
    Vec3::new(0.0, BOARD_HEIGHT, back + SHELF / 4.0),
    Across::X,
    PLANK,
  );
  kit.worn(
    &dark_wood(),
    [WIDTH, SHELF, RACK_DEPTH],
    Vec3::new(0.0, HEIGHT - SHELF, shelf_z),
  );

  let plates = nearest(inner / PLATE_PITCH).saturating_sub(1).max(1);
  let stood = back + SHELF / 2.0 + PLATE_FOOT + PLATE_RADIUS * 2.0 * PLATE_LEAN.sin();

  for (row, rise) in RACK_SHELVES.into_iter().enumerate() {
    let y = BOARD_HEIGHT + rise;

    kit.worn(
      &dark_wood(),
      [inner, SHELF, RACK_DEPTH - SHELF / 2.0],
      Vec3::new(0.0, y - SHELF, shelf_z + SHELF / 4.0),
    );

    if !kit.shows(PLATE_RADIUS) {
      // Too far to tell the plates apart: the row as one band of pewter and wood
      // mixed, as wide and as tall as the plates stand.
      kit.block(
        &mixed(&pewter(), &pale_wood(), 0.5),
        [
          PLATE_PITCH * real(plates) * PLATES_FILL,
          PLATE_RADIUS * 2.0 * PLATES_FILL,
          SHELF,
        ],
        Vec3::new(0.0, y, shelf_z),
      );

      continue;
    }

    for at in 0..plates {
      let x = PLATE_PITCH * (real(at) - real(plates - 1) / 2.0);
      let paint = if (at + row) % 2 == 0 {
        pewter()
      } else {
        pale_wood()
      };

      plate_on_edge(
        kit,
        &paint,
        Vec3::new(x, y, stood.min(shelf_z + RACK_DEPTH / 2.0)),
        PLATE_LEAN,
      );
    }
  }

  // What stands on the board under the rack.
  let stand_z = back + RACK_DEPTH;

  for (at, share) in WARES_AT.into_iter().enumerate() {
    let on = Vec3::new(share * WIDTH, BOARD_HEIGHT, stand_z);

    match at % 3 {
      0 => jug(kit, &earthenware(), on),
      1 => mug(kit, on),
      _ => bowl(kit, &pale_wood(), on),
    }
  }
}

/// How much of the band a row of plates stands in, they cover: round plates fill about
/// four fifths of the squares they stand in.
const PLATES_FILL: f64 = 0.8;
