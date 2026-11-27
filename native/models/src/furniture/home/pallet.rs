//! A straw pallet: a tick on the floor with a blanket thrown over it.

use crate::math::Vec3;
use crate::mesh::Surface;
use crate::model::MarkerKind;

use super::super::bedding::{blanket, pillow, tick, tick_top};
use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{cloth, linen, straw};
use super::super::piece::Piece;

/// Width of a pallet, in metres: two and a half feet, a servant's bed.
const WIDTH: f64 = 0.78;

/// Length of a pallet, in metres: the sleeper's 1.75 m and a hand at each end.
const LENGTH: f64 = 1.9;

/// Thickness of the tick, in metres: a sack of straw trodden down to a hand's depth.
const THICKNESS: f64 = 0.13;

/// How deep the sleeper's hollow is, in metres.
const SAG: f64 = 0.03;

/// How much wider than the tick the blanket is each side, in metres.
const BLANKET_OVER: f64 = 0.012;

/// The share of the pallet's length the blanket covers, from the foot.
const BLANKET_SHARE: f64 = 0.62;

/// How far the blanket hangs down the tick's sides, in metres.
const BLANKET_DROP: f64 = 0.08;

/// The most the blanket's folds stand over the tick, in metres: its doubled thickness,
/// its rucks and its turned-back hem.
const BLANKET_RISE: f64 = 0.1;

/// The bolster at the head: its width, height and depth, in metres. A sack of chaff,
/// no higher than the blanket's rucks.
const BOLSTER: [f64; 3] = [0.6, 0.07, 0.22];

/// The room a pallet takes.
pub(in crate::furniture) fn pallet_extent() -> Extent {
  Extent::floor(WIDTH + BLANKET_OVER * 2.0, LENGTH, THICKNESS + BLANKET_RISE)
}

/// A pallet of `blanket_color` lying with its head to the north.
pub(in crate::furniture) fn pallet(kit: &mut Kit, piece: &Piece, blanket_color: [u8; 3]) {
  kit.mark(MarkerKind::Bed, Vec3::Y * THICKNESS);

  if kit.is_stand_in() {
    kit.stand_in(piece, &straw());

    return;
  }

  tick(
    kit,
    &straw().on(Surface::Cloth),
    [WIDTH, THICKNESS, LENGTH],
    Vec3::ZERO,
    SAG,
  );

  pillow(
    kit,
    &linen(),
    BOLSTER,
    Vec3::new(0.0, THICKNESS * BOLSTER_SUNK, -LENGTH / 2.0 + BOLSTER[2]),
  );

  let covered = LENGTH * BLANKET_SHARE;
  let from = 1.0 - BLANKET_SHARE;

  blanket(
    kit,
    &cloth(blanket_color),
    (WIDTH + BLANKET_OVER * 2.0, covered),
    Vec3::new(0.0, THICKNESS - BLANKET_DROP, (LENGTH - covered) / 2.0),
    0.0,
    |u, v| {
      BLANKET_DROP - THICKNESS
        + tick_top(THICKNESS, SAG, u, from + BLANKET_SHARE * v).max(THICKNESS)
    },
  );
}

/// How far up the tick's thickness the bolster's underside lies: it beds into the
/// rounded head of the tick.
const BOLSTER_SUNK: f64 = 0.9;
