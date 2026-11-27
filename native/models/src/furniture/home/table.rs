//! A trestle table.

use crate::math::{Frame, Vec3};
use crate::number::{real, whole};

use super::super::across::Across;

use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};
use super::super::piece_extent::TABLE_HEIGHT;

/// Thickness of the top's planks, in metres: inch-and-a-half oak boards.
const TOP_THICKNESS: f64 = 0.04;

/// Width of one plank of the top, in metres: an eight-inch board.
const PLANK_WIDTH: f64 = 0.2;

/// How far in from each end of the top a trestle stands, in metres: knee room at the
/// table's end.
const TRESTLE_INSET: f64 = 0.25;

/// Side of a trestle's square leg, in metres: three-inch stock.
const LEG_SIDE: f64 = 0.07;

/// How far a trestle's legs lean in from the upright, in radians: about 11°, the splay
/// that keeps an A-frame from racking.
const LEG_SPLAY: f64 = 0.2;

/// Height of the rail that joins a trestle's two legs under the top, in metres.
const HEAD_RAIL: f64 = 0.07;

/// Height of the stretcher that joins the two trestles above the floor, in metres: clear
/// of a sitter's feet.
const STRETCHER_HEIGHT: f64 = 0.28;

/// The stretcher's width and height, in metres: a 3-by-1½ rail on edge.
const STRETCHER: (f64, f64) = (0.04, 0.08);

/// Radius of the pegs that pin the stretcher, in metres: a three-quarter-inch treenail.
const PEG_RADIUS: f64 = 0.012;

/// How far a peg stands out of the trestle, in metres.
const PEG_LENGTH: f64 = 0.05;

/// Sides of a peg up close.
const PEG_SIDES: usize = 6;

/// The farthest a top may span between two trestles, in metres: an inch-and-a-half oak
/// board carries a leaning elbow over six feet without sagging to the eye.
const TRESTLE_SPAN: f64 = 1.9;

/// A trestle table `width` by `depth` metres with its top at [`TABLE_HEIGHT`].
pub(in crate::furniture) fn table(kit: &mut Kit, width: f64, depth: f64) {
  let under = TABLE_HEIGHT - TOP_THICKNESS;
  kit.planks(
    &wood(),
    [width, TOP_THICKNESS, depth],
    Vec3::Y * under,
    Across::Z,
    PLANK_WIDTH,
  );

  // A leaning leg's foot dips by this much at its low corner, so it is lifted by as
  // much to stand on the floor.
  let dip = LEG_SIDE / 2.0 * LEG_SPLAY.sin();
  let rail_foot = under - HEAD_RAIL;
  let leg = (rail_foot + HEAD_RAIL / 2.0 - dip) / LEG_SPLAY.cos();
  let foot = depth / 2.0 - LEG_SIDE;
  let trestle_x = (width / 2.0 - TRESTLE_INSET).max(LEG_SIDE);

  // A trestle near each end, and more between them wherever the top would otherwise
  // span farther than a board can without sagging.
  let trestles = (whole(trestle_x * 2.0 / TRESTLE_SPAN) + 1).max(1) + 1;

  for trestle in 0..trestles {
    let x = trestle_x * (real(trestle) / real(trestles - 1) * 2.0 - 1.0);
    let end = if x < 0.0 { -1.0 } else { 1.0 };

    if kit.is_stand_in() {
      // From the horizon a trestle is one post as wide, seen from the end, as its two
      // legs together.
      kit.block(
        &dark_wood(),
        [LEG_SIDE, under, LEG_SIDE * 2.0],
        Vec3::new(x, 0.0, 0.0),
      );

      continue;
    }

    for side in [-1.0, 1.0] {
      // A positive turn about x tips a post's top toward +z; each leg leans inward.
      let frame = Frame::IDENTITY
        .turned_about(Vec3::X, -side * LEG_SPLAY)
        .moved(Vec3::new(x, dip, side * foot));

      kit.worn_placed(&dark_wood(), [LEG_SIDE, leg, LEG_SIDE], &frame);
    }

    // How far apart the two legs are at a height, over their outside faces.
    let spread = |height: f64| (foot - height * LEG_SPLAY.tan()).max(LEG_SIDE) * 2.0 + LEG_SIDE;

    kit.worn(
      &dark_wood(),
      [LEG_SIDE, HEAD_RAIL, spread(rail_foot)],
      Vec3::new(x, rail_foot, 0.0),
    );
    kit.worn(
      &dark_wood(),
      [STRETCHER.0, STRETCHER.1, spread(STRETCHER_HEIGHT)],
      Vec3::new(x, STRETCHER_HEIGHT, 0.0),
    );

    if kit.shows(PEG_RADIUS * 2.0) {
      let from = Vec3::new(x, STRETCHER_HEIGHT + STRETCHER.1 / 2.0, 0.0);
      let to = from + Vec3::X * (end * (LEG_SIDE / 2.0 + PEG_LENGTH));

      kit.rod(&wood(), from, to, (PEG_RADIUS, PEG_RADIUS), PEG_SIDES);
    }
  }

  if kit.is_stand_in() {
    return;
  }

  kit.worn(
    &dark_wood(),
    [trestle_x * 2.0, STRETCHER.1, STRETCHER.0],
    Vec3::new(0.0, STRETCHER_HEIGHT, 0.0),
  );
}
