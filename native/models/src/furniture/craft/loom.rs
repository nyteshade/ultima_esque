//! A weaver's treadle loom.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::shape::lathe;

use super::super::extent::Extent;
use super::super::form::draped;
use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, linen, wood};
use super::super::piece::Piece;
use super::super::piece_extent::SEAT_HEIGHT;

/// Width of the loom's frame, in metres: it weaves a broadcloth's half width, a yard,
/// with a hand each side.
const WIDTH: f64 = 1.5;

/// Depth of the frame from the warp beam to the breast beam, in metres.
const FRAME_DEPTH: f64 = 1.4;

/// Height of the frame, in metres: the heddles hang from its top, above the weaver's
/// head as he sits.
const HEIGHT: f64 = 1.75;

/// Side of the frame's four posts and its rails, in metres: four-inch oak.
const POST: f64 = 0.09;

/// Height of the warp where it runs from beam to beam, in metres: the weaver's elbows.
const WARP_HEIGHT: f64 = 0.88;

/// Radius of the breast beam, over which the cloth comes to the weaver, in metres.
const BREAST_BEAM: f64 = 0.045;

/// Radius of the warp beam with its warp wound on it, in metres.
const WARP_BEAM: f64 = 0.09;

/// Sides of a beam up close.
const BEAM_SIDES: usize = 14;

/// Width of the warp, in metres.
const WARP: f64 = 1.1;

/// The share of the warp's run, from the weaver, that is woven cloth.
const WOVEN: f64 = 0.28;

/// The two heddle frames: each one's height and thickness, in metres, and how far
/// north of the middle of the frame each hangs.
const HEDDLES: (f64, f64, [f64; 2]) = (0.34, 0.018, [0.02, 0.14]);

/// How far the shed opens: one heddle frame hangs this far above the warp and the
/// other this far below, in metres.
const SHED: f64 = 0.05;

/// How far south of the middle of the frame the beater hangs, in metres.
const BEATER_AT: f64 = 0.3;

/// The beater's batten: its height and thickness, in metres.
const BATTEN: (f64, f64) = (0.1, 0.035);

/// Half the thickness of the cords the heddles hang by, in metres.
const CORD: f64 = 0.005;

/// Sides of a cord: square at every level.
const CORD_SIDES: usize = 4;

/// The weaver's bench: its depth and thickness, in metres.
const BENCH: (f64, f64) = (0.26, 0.04);

/// Depth of the whole piece, in metres: the frame and the bench before it.
const DEPTH: f64 = FRAME_DEPTH + BENCH.0;

/// A treadle: its width, thickness and length, in metres.
const TREADLE: [f64; 3] = [0.09, 0.025, 0.75];

/// How far the weaver's end of each treadle is lifted off the floor, in metres.
const TREADLE_LIFT: f64 = 0.1;

/// The room a loom takes.
pub(in crate::furniture) fn loom_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT)
}

/// A treadle loom, its weaver sitting at its south side: a frame of four posts, the
/// warp of linen thread running from the warp beam at the back to the breast beam,
/// woven into cloth of `weave` at the weaver's end, two heddle frames and a beater
/// hung from the top, two treadles and a bench.
pub(in crate::furniture) fn loom(kit: &mut Kit, piece: &Piece, weave: [u8; 3]) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let north = -DEPTH / 2.0;
  let south = north + FRAME_DEPTH;
  let middle = north + FRAME_DEPTH / 2.0;
  let (post_x, inner) = ((WIDTH - POST) / 2.0, WIDTH - POST * 2.0);

  for side in [-1.0, 1.0] {
    for z in [north + POST / 2.0, south - POST / 2.0] {
      kit.worn(
        &dark_wood(),
        [POST, HEIGHT, POST],
        Vec3::new(side * post_x, 0.0, z),
      );
    }

    for y in [HEIGHT - POST, WARP_HEIGHT - POST * 2.0] {
      kit.worn(
        &dark_wood(),
        [POST / 2.0, POST, FRAME_DEPTH - POST * 2.0],
        Vec3::new(side * post_x, y, middle),
      );
    }
  }

  for z in [middle - HEDDLES.2[1], middle + BEATER_AT] {
    kit.worn(
      &dark_wood(),
      [inner, POST / 2.0, POST / 2.0],
      Vec3::new(0.0, HEIGHT - POST / 2.0, z),
    );
  }

  // A beam is turned standing, then laid across the frame.
  let laid = |radius: f64, z: f64| {
    Frame::IDENTITY
      .turned_about(Vec3::Z, FRAC_PI_2)
      .moved(Vec3::new(inner / 2.0, WARP_HEIGHT - radius, z))
  };
  let (breast_z, warp_z) = (south - POST / 2.0, north + WARP_BEAM);

  kit.solid(
    lathe(
      &[(BREAST_BEAM, 0.0), (BREAST_BEAM, inner)],
      kit.fair_sides(BEAM_SIDES),
    )
    .placed(&laid(BREAST_BEAM, breast_z)),
    // A beam is turned: its grain runs along it, across the loom.
    &kit.grained(&wood(), Vec3::X),
    Shading::Soft,
  );
  kit.solid(
    lathe(
      &[(WARP_BEAM, 0.0), (WARP_BEAM, inner)],
      kit.fair_sides(BEAM_SIDES),
    )
    .placed(&laid(WARP_BEAM, warp_z)),
    &linen(),
    Shading::Soft,
  );

  // The warp, and the cloth already woven at the weaver's end of it.
  let run = |from: f64, to: f64| {
    draped(1, 1, move |u, v| {
      Vec3::new(
        (u - 0.5) * WARP,
        WARP_HEIGHT,
        warp_z + (breast_z - warp_z) * (from + (to - from) * v),
      )
    })
  };

  kit.sheet(run(0.0, 1.0 - WOVEN), &linen(), Shading::Flat);
  kit.sheet(run(1.0 - WOVEN, 1.0), &cloth(weave), Shading::Flat);

  for (at, back) in HEDDLES.2.into_iter().enumerate() {
    let z = middle - back;
    let lift = if at == 0 { SHED } else { -SHED };
    let foot = WARP_HEIGHT - HEDDLES.0 / 2.0 + lift;

    for y in [foot, foot + HEDDLES.0 - HEDDLES.1] {
      kit.worn(
        &wood(),
        [WARP + POST, HEDDLES.1, HEDDLES.1],
        Vec3::new(0.0, y, z),
      );
    }

    if kit.detail.is_near() {
      // The heddles: a row of cords from shaft to shaft, one for each few warp threads.
      let cords = kit.detail.count(HEDDLE_CORDS).max(2);

      for cord in 0..cords {
        let x = WARP * (crate::number::real(cord) / crate::number::real(cords - 1) - 0.5);

        kit.bar(
          &linen(),
          Vec3::new(x, foot + HEDDLES.1, z),
          Vec3::new(x, foot + HEDDLES.0 - HEDDLES.1, z),
          HEDDLE_CORD,
          CORD_SIDES,
        );
      }
    }

    for side in [-1.0, 1.0] {
      kit.bar(
        &linen(),
        Vec3::new(side * WARP / 2.0, foot + HEDDLES.0, z),
        Vec3::new(
          side * WARP / 2.0,
          HEIGHT - POST / 2.0,
          middle - HEDDLES.2[1],
        ),
        CORD,
        CORD_SIDES,
      );
    }
  }

  // The beater: two swords hung from the top, and the batten that holds the reed.
  let beater_z = middle + BEATER_AT;

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [
        BATTEN.1,
        HEIGHT - POST / 2.0 - WARP_HEIGHT + BATTEN.0,
        BATTEN.1,
      ],
      Vec3::new(side * (WARP + POST) / 2.0, WARP_HEIGHT - BATTEN.0, beater_z),
    );
  }

  kit.worn(
    &wood(),
    [WARP + POST, BATTEN.0, BATTEN.1],
    Vec3::new(0.0, WARP_HEIGHT - BATTEN.0 / 2.0, beater_z),
  );

  for side in [-1.0, 1.0] {
    let slope = (TREADLE_LIFT / TREADLE[2]).asin();
    let lying = Frame::IDENTITY
      .moved(Vec3::Z * (-TREADLE[2] / 2.0))
      .turned_about(Vec3::X, -slope)
      .moved(Vec3::new(
        side * TREADLE[0],
        TREADLE_LIFT,
        south - POST - TREADLE[1],
      ));

    kit.worn_placed(&dark_wood(), TREADLE, &lying);
  }

  kit.worn(
    &wood(),
    [inner, BENCH.1, BENCH.0],
    Vec3::new(0.0, SEAT_HEIGHT - BENCH.1, south + BENCH.0 / 2.0),
  );

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [POST / 2.0, SEAT_HEIGHT - BENCH.1, BENCH.0],
      Vec3::new(side * (inner - POST) / 2.0, 0.0, south + BENCH.0 / 2.0),
    );
  }
}

/// How many heddle cords each shaft carries, up close.
const HEDDLE_CORDS: usize = 28;

/// Half the thickness of a heddle cord as it is drawn, in metres.
const HEDDLE_CORD: f64 = 0.002;
