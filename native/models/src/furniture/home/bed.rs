//! A single bed.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::MarkerKind;
use crate::shape::{bevel_block, block};

use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, linen, straw};
use super::super::piece::Piece;
use super::super::piece_extent::{BED_HEAD_HEIGHT, BED_LENGTH, BED_WIDTH};

/// Side of a bed post, in metres: three-inch stock.
const POST: f64 = 0.07;

/// Height of the posts at the foot of the bed, in metres.
const FOOT_HEIGHT: f64 = 0.55;

/// Height of the underside of the side rails, in metres: room for a chest beneath.
const RAIL_FOOT: f64 = 0.22;

/// A side rail's thickness and height, in metres: a 6-by-1½ board on edge.
const RAIL: (f64, f64) = (0.035, 0.15);

/// Thickness of the head and foot boards, in metres.
const BOARD: f64 = 0.025;

/// Thickness of the straw mattress, in metres: a tick stuffed a hand deep.
const MATTRESS: f64 = 0.14;

/// How far the mattress stands in from the frame all round, in metres.
const MATTRESS_INSET: f64 = 0.01;

/// The pillow's width, height and depth, in metres.
const PILLOW: [f64; 3] = [0.55, 0.09, 0.32];

/// The share of the bed's length the blanket covers, from the foot.
const BLANKET_SHARE: f64 = 0.68;

/// Thickness of the blanket over the mattress, in metres: folded wool.
const BLANKET: f64 = 0.03;

/// How far the blanket hangs down each side of the mattress, in metres.
const BLANKET_DROP: f64 = 0.1;

/// Width of the turned-back fold at the top of the blanket, in metres.
const BLANKET_FOLD: f64 = 0.18;

/// How rounded the mattress, pillow and blanket are at their edges, in metres.
const SOFT_EDGE: f64 = 0.03;

/// How many slats carry the mattress.
const SLATS: usize = 7;

/// A slat's thickness and width, in metres.
const SLAT: (f64, f64) = (0.02, 0.09);

/// Where a sleeper's middle lies above the floor, in metres: on the mattress.
const LYING_HEIGHT: f64 = RAIL_FOOT + RAIL.1 + MATTRESS;

/// A single bed with its headboard to the north, covered with a blanket of `blanket`.
pub(in crate::furniture) fn bed(kit: &mut Kit, piece: &Piece, blanket: [u8; 3]) {
  kit.mark(MarkerKind::Bed, Vec3::new(0.0, LYING_HEIGHT, 0.0));

  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let (half_width, half_length) = (BED_WIDTH / 2.0, BED_LENGTH / 2.0);
  let (post_x, post_z) = (half_width - POST / 2.0, half_length - POST / 2.0);
  let timber = dark_wood();

  for (end, height) in [(-1.0, BED_HEAD_HEIGHT), (1.0, FOOT_HEIGHT)] {
    for side in [-1.0, 1.0] {
      kit.worn(
        &timber,
        [POST, height, POST],
        Vec3::new(side * post_x, 0.0, end * post_z),
      );
    }

    // The board between the two posts, from the rail up to just under their tops.
    let board = height - RAIL_FOOT - POST / 2.0;

    kit.worn(
      &timber,
      [BED_WIDTH - POST * 2.0, board, BOARD],
      Vec3::new(0.0, RAIL_FOOT, end * post_z),
    );
  }

  for side in [-1.0, 1.0] {
    kit.worn(
      &timber,
      [RAIL.0, RAIL.1, BED_LENGTH - POST * 2.0],
      Vec3::new(side * (half_width - RAIL.0 / 2.0), RAIL_FOOT, 0.0),
    );
  }

  let bedding_width = BED_WIDTH - RAIL.0 * 2.0 - MATTRESS_INSET * 2.0;
  let bedding_length = BED_LENGTH - POST * 2.0 - MATTRESS_INSET * 2.0;
  let mattress_foot = RAIL_FOOT + RAIL.1 - MATTRESS / 2.0;
  let mattress_top = mattress_foot + MATTRESS;

  if kit.shows(SLAT.0) {
    for slat in 0..SLATS {
      let z =
        bedding_length * ((crate::number::real(slat) + 0.5) / crate::number::real(SLATS) - 0.5);

      kit.block(
        &timber,
        [BED_WIDTH - RAIL.0 * 2.0, SLAT.0, SLAT.1],
        Vec3::new(0.0, mattress_foot - SLAT.0, z),
      );
    }
  }

  soft(
    kit,
    &straw().on(Surface::Cloth),
    [bedding_width, MATTRESS, bedding_length],
    Vec3::new(0.0, mattress_foot, 0.0),
  );
  soft(
    kit,
    &linen(),
    PILLOW,
    Vec3::new(
      0.0,
      mattress_top - SOFT_EDGE / 2.0,
      -bedding_length / 2.0 + PILLOW[2] / 2.0 + SOFT_EDGE,
    ),
  );

  // The blanket lies over the foot end, a little wider than the mattress, and hangs
  // down inside the rails' line.
  let covered = bedding_length * BLANKET_SHARE;
  let blanket_z = bedding_length / 2.0 - covered / 2.0;
  let wool = cloth(blanket);

  soft(
    kit,
    &wool,
    [
      bedding_width + MATTRESS_INSET,
      BLANKET + BLANKET_DROP,
      covered,
    ],
    Vec3::new(0.0, mattress_top - BLANKET_DROP, blanket_z),
  );

  if kit.shows(BLANKET) {
    soft(
      kit,
      &wool.toned(FOLD_TONE),
      [bedding_width + MATTRESS_INSET, BLANKET * 2.0, BLANKET_FOLD],
      Vec3::new(
        0.0,
        mattress_top,
        blanket_z - covered / 2.0 + BLANKET_FOLD / 2.0,
      ),
    );
  }
}

/// Adds a box with well-rounded edges, lit as one soft form: bedding.
fn soft(kit: &mut Kit, paint: &Paint, size: [f64; 3], at: Vec3) {
  let shape = if kit.shows(SOFT_EDGE) {
    bevel_block(size[0], size[1], size[2], SOFT_EDGE)
  } else {
    block(size[0], size[1], size[2])
  };

  kit.solid(shape.moved(at), paint, Shading::Soft);
}

/// How much lighter the turned-back fold of a blanket is than its face: the paler
/// underside of a napped cloth.
const FOLD_TONE: f64 = 1.25;
