//! A wooden crate.

use crate::math::Vec3;

use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood_of};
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

  if kit.is_stand_in() || !kit.shows(BATTEN) {
    kit.stand_in(piece, &boards);

    return;
  }

  let inner = side - SET_IN * 2.0;
  let edge = side / 2.0 - BATTEN / 2.0;
  let frame = dark_wood();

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
}
