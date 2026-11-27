//! A wooden crate.

use crate::math::Vec3;

use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, mixed, rope, wood_of};
use super::super::piece::Piece;

/// Colour of a crate's boards. Same value as the crate in
/// `renderer/interiors/furniture/crate.js`.
const BOARDS: [u8; 3] = [0x8a, 0x6a, 0x42];

/// Side of the battens that frame a crate, in metres: two-inch square stock.
const BATTEN: f64 = 0.05;

/// How far the boards are set in behind the battens, in metres.
const SET_IN: f64 = 0.015;

/// Width of one lid board, in metres, where a crate is big enough for several.
const LID_BOARD: f64 = 0.15;

/// The gap between lid boards, in metres.
const LID_GAP: f64 = 0.006;

/// A crate `side` metres each way: boards set in a frame of battens, with a boarded lid.
pub(in crate::furniture) fn crate_box(kit: &mut Kit, piece: &Piece, side: f64) {
  let boards = wood_of(BOARDS);

  let frame = dark_wood();

  if kit.is_stand_in() || !kit.shows(BATTEN) {
    // The battens frame every face, a batten wide round its edge: the box takes the
    // colour the boards and that frame blur to, by the share of each face it covers.
    let open = (side - BATTEN * 2.0) / side;

    kit.stand_in(piece, &mixed(&boards, &frame, 1.0 - open * open));

    return;
  }

  let inner = side - SET_IN * 2.0;
  let edge = side / 2.0 - BATTEN / 2.0;

  kit.block(
    &boards,
    [inner, inner - SET_IN, inner],
    Vec3::new(0.0, SET_IN, 0.0),
  );

  for x in [-edge, edge] {
    for z in [-edge, edge] {
      kit.worn(&frame, [BATTEN, side, BATTEN], Vec3::new(x, 0.0, z));
    }
  }

  let rail = side - BATTEN * 2.0;

  for y in [0.0, side - BATTEN] {
    for far in [-edge, edge] {
      kit.worn(&frame, [rail, BATTEN, BATTEN], Vec3::new(0.0, y, far));
      kit.worn(&frame, [BATTEN, BATTEN, rail], Vec3::new(far, y, 0.0));
    }
  }

  // The lid's boards lie inside the top frame, their tops level with it.
  let count = crate::number::nearest(rail / LID_BOARD).max(1);
  let width = rail / crate::number::real(count);

  for board in 0..count {
    let z = -rail / 2.0 + width * (crate::number::real(board) + 0.5);

    kit.block(
      &boards,
      [rail, SET_IN, width - LID_GAP],
      Vec3::new(0.0, side - SET_IN, z),
    );
  }

  if !kit.shows(NAIL * 2.0) {
    return;
  }

  // Two nail heads at each end of every rail of the frame, on the four sides.
  for turn in 0..4 {
    let face = crate::math::Frame::IDENTITY
      .moved(Vec3::Z * (side / 2.0))
      .turned_y(std::f64::consts::FRAC_PI_2 * crate::number::real(turn));

    kit.within(&face, |kit| {
      for x in [-edge, edge] {
        for y in [BATTEN / 2.0, side - BATTEN / 2.0] {
          for off in [-1.0, 1.0] {
            kit.block(
              &iron(),
              [NAIL * 2.0, NAIL * 2.0, NAIL],
              Vec3::new(x + off * BATTEN / 4.0, y - NAIL, -NAIL / 2.0),
            );
          }
        }
      }
    });
  }

  // A rope becket on two opposite sides, to carry it by.
  for end in [-1.0, 1.0] {
    let out = end * (side / 2.0 - SET_IN + ROPE);
    let path: Vec<(Vec3, f64)> = BECKET
      .iter()
      .map(|&(along, drop)| {
        (
          Vec3::new(out, side * BECKET_AT - side * drop, side * along),
          ROPE,
        )
      })
      .collect();

    kit.solid(
      crate::shape::tube(&path, kit.fair_sides(ROPE_SIDES)),
      &rope(),
      crate::mesh::Shading::Soft,
    );
  }
}

/// Half the size of a nail's head, in metres: a rose-headed nail half an inch across.
const NAIL: f64 = 0.006;

/// Radius of the rope of the beckets, in metres: half-inch hemp.
const ROPE: f64 = 0.007;

/// Sides of the rope up close.
const ROPE_SIDES: usize = 6;

/// How far up the crate's side a becket is knotted through, as a share of its height.
const BECKET_AT: f64 = 0.7;

/// A becket's hang, each (how far along the side from its middle, how far below its
/// knots), as shares of the crate's side: a shallow loop between two holes.
const BECKET: [(f64, f64); 4] = [(-0.16, 0.0), (-0.09, 0.1), (0.09, 0.1), (0.16, 0.0)];
