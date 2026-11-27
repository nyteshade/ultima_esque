//! A manger.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::{Lattice, lump};

use super::super::fit::fitted;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, straw, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{TROUGH_DEPTH, TROUGH_HEIGHT, TROUGH_WIDTH};

/// Side of a leg, in metres: three-inch posts.
const LEG: f64 = 0.07;

/// Height of the underside of the trough's box, in metres: a horse's knee.
const BOX_FOOT: f64 = 0.55;

/// Thickness of the box's boards, in metres.
const BOARD: f64 = 0.03;

/// How far below the rim the hay lies, in metres.
const HAY_BELOW_RIM: f64 = 0.05;

/// How full of hay the box is at its edges, as a share of its depth.
const HAY_LEVEL: f64 = 0.55;

/// How many times the hay's ball is cut finer up close.
const HAY_CUTS: u32 = 3;

/// How lumpy the hay is, as a share of its size.
const HAY_LUMPS: f64 = 0.3;

/// The seed the hay's lumps come from. Any fixed number serves.
const HAY_SEED: u32 = 97;

/// The brace between each pair of legs: its height above the floor and its size on
/// edge, in metres.
const BRACE: (f64, f64, f64) = (0.2, 0.08, 0.03);

/// A manger: a long open box on four legs, half full of hay.
pub(in crate::furniture) fn trough(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let (half_width, half_depth) = (TROUGH_WIDTH / 2.0, TROUGH_DEPTH / 2.0);
  let leg_x = half_width - LEG / 2.0;
  let leg_z = half_depth - LEG / 2.0;

  for x in [-leg_x, leg_x] {
    for z in [-leg_z, leg_z] {
      kit.worn(
        &dark_wood(),
        [LEG, TROUGH_HEIGHT, LEG],
        Vec3::new(x, 0.0, z),
      );
    }

    kit.worn(
      &dark_wood(),
      [BRACE.2, BRACE.1, TROUGH_DEPTH - LEG * 2.0],
      Vec3::new(x, BRACE.0, 0.0),
    );
  }

  // The box, open at the top: a lattice with its inside emptied.
  let (out_x, out_z) = (half_width - LEG, half_depth);
  let mut boards = Lattice::new(
    &[-out_x, -out_x + BOARD, out_x - BOARD, out_x],
    &[BOX_FOOT, BOX_FOOT + BOARD, TROUGH_HEIGHT],
    &[-out_z, -out_z + BOARD, out_z - BOARD, out_z],
  );

  boards.fill((-out_x, out_x), (BOX_FOOT, TROUGH_HEIGHT), (-out_z, out_z));
  boards.cut(
    (-out_x + BOARD, out_x - BOARD),
    (BOX_FOOT + BOARD, TROUGH_HEIGHT),
    (-out_z + BOARD, out_z - BOARD),
  );
  // The box's boards run along its longer side.
  let long_way = if out_x >= out_z { Vec3::X } else { Vec3::Z };

  kit.solid(
    boards.skin(Vec3::new).shape_of(|_| true),
    &kit.grained(&wood(), long_way),
    Shading::Flat,
  );

  let hay = fitted(
    lump(1.0, kit.detail.cuts(HAY_CUTS), HAY_LUMPS, HAY_SEED),
    Vec3::new(-out_x + BOARD, BOX_FOOT + BOARD, -out_z + BOARD),
    Vec3::new(out_x - BOARD, TROUGH_HEIGHT - HAY_BELOW_RIM, out_z - BOARD),
  );

  // Hay fills the box part way all over, and is heaped in the middle on top of that.
  let level = (TROUGH_HEIGHT - BOX_FOOT - BOARD) * HAY_LEVEL;

  kit.block(
    &straw(),
    [(out_x - BOARD) * 2.0, level, (out_z - BOARD) * 2.0],
    Vec3::Y * (BOX_FOOT + BOARD),
  );
  kit.solid(hay, &straw(), Shading::Round);
}
