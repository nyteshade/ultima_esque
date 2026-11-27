//! A washstand: a small table with a basin and a ewer, and a towel on its rail.

use std::f64::consts::PI;

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;

use super::super::extent::Extent;
use super::super::form::draped;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, earthenware, linen, pewter, wood};
use super::super::piece::Piece;
use super::super::wares::{JUG_HEIGHT, bowl, jug};

/// Width of the stand over its towel rail, in metres.
const WIDTH: f64 = 0.7;

/// Depth of the stand, in metres.
const DEPTH: f64 = 0.42;

/// Height of the stand's top, in metres: 0.8, to wash at standing without stooping.
const TOP_HEIGHT: f64 = 0.8;

/// Width of the top, in metres: the stand less the towel rail at its east end.
const TOP_WIDTH: f64 = 0.6;

/// Thickness of the top and the shelf, in metres.
const BOARD: f64 = 0.025;

/// Side of the four legs, in metres.
const LEG: f64 = 0.04;

/// Height of the shelf between the legs, in metres.
const SHELF: f64 = 0.2;

/// Height of the rail under the top, in metres.
const APRON: f64 = 0.08;

/// How many times larger than an eating bowl the basin is: fifteen inches across.
const BASIN: f64 = 2.1;

/// How many times larger than a table jug the ewer is.
const EWER: f64 = 1.15;

/// Radius of the towel rail, in metres.
const RAIL: f64 = 0.011;

/// Sides of the rail up close.
const RAIL_SIDES: usize = 8;

/// The towel: its width along the rail and how far it hangs down each side, in metres.
const TOWEL: (f64, f64) = (0.3, 0.32);

/// Squares the towel is cut into over the rail, up close.
const TOWEL_SQUARES: usize = 10;

/// The room a washstand takes.
pub(in crate::furniture) fn washstand_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, TOP_HEIGHT + JUG_HEIGHT * EWER)
}

/// A washstand with its back to the north: four legs, a shelf, a top carrying a pewter
/// basin and an earthenware ewer, and a towel over a rail at its east end.
pub(in crate::furniture) fn washstand(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let west = -WIDTH / 2.0;
  let middle = west + TOP_WIDTH / 2.0;
  let under = TOP_HEIGHT - BOARD;
  let (leg_x, leg_z) = ((TOP_WIDTH - LEG) / 2.0, (DEPTH - LEG) / 2.0);

  for side in [-1.0, 1.0] {
    for end in [-1.0, 1.0] {
      kit.worn(
        &dark_wood(),
        [LEG, under, LEG],
        Vec3::new(middle + side * leg_x, 0.0, end * leg_z),
      );
    }

    kit.worn(
      &dark_wood(),
      [TOP_WIDTH - LEG * 2.0, APRON, BOARD],
      Vec3::new(middle, under - APRON, side * leg_z),
    );
  }

  kit.worn(
    &wood(),
    [TOP_WIDTH, BOARD, DEPTH],
    Vec3::new(middle, under, 0.0),
  );
  kit.worn(
    &wood(),
    [TOP_WIDTH - LEG, BOARD, DEPTH - LEG],
    Vec3::new(middle, SHELF, 0.0),
  );

  let on = |x: f64, scale: f64| {
    Frame::IDENTITY
      .scaled(Vec3::new(scale, scale, scale))
      .moved(Vec3::new(middle + x, TOP_HEIGHT, 0.0))
  };

  kit.within(&on(-TOP_WIDTH * WARES_AT, BASIN), |kit| {
    bowl(kit, &pewter(), Vec3::ZERO);
  });
  kit.within(&on(TOP_WIDTH * WARES_AT * EWER_OUT, EWER), |kit| {
    jug(kit, &earthenware(), Vec3::ZERO);
  });

  // The towel rail: a bar held out past the east legs.
  let rail_x = WIDTH / 2.0 - RAIL * 2.0;
  let rail_y = TOP_HEIGHT - RAIL * 2.0;
  let reach = DEPTH / 2.0 - RAIL;

  kit.bar(
    &dark_wood(),
    Vec3::new(rail_x, rail_y, -reach),
    Vec3::new(rail_x, rail_y, reach),
    RAIL,
    RAIL_SIDES,
  );

  for end in [-1.0, 1.0] {
    kit.bar(
      &dark_wood(),
      Vec3::new(middle + leg_x, rail_y, end * (reach - RAIL)),
      Vec3::new(rail_x, rail_y, end * (reach - RAIL)),
      RAIL,
      RAIL_SIDES,
    );
  }

  if kit.shows(TOWEL.0) {
    let squares = kit.detail.bands(TOWEL_SQUARES).max(2);
    // Over the rail and down each side of it.
    let towel = draped(1, squares, |u, v| {
      let round = (v - 0.5) * PI;
      let hang = TOWEL.1 * (1.0 - round.cos());

      Vec3::new(
        rail_x + (RAIL * 2.0) * round.sin().clamp(-1.0, 1.0) * TOWEL_OFF,
        rail_y + RAIL * 2.0 - hang,
        (u - 0.5) * TOWEL.0,
      )
    });

    kit.sheet(towel, &linen(), Shading::Soft);
  }
}

/// How far from the middle of the top the basin and the ewer stand, as a share of the
/// top's width.
const WARES_AT: f64 = 0.17;

/// How much farther out than the basin the ewer stands, as a multiple.
const EWER_OUT: f64 = 1.75;

/// How far each side of the rail's middle the towel hangs, in rail thicknesses: just
/// clear of the bar.
const TOWEL_OFF: f64 = 0.6;
