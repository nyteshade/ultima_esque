//! A rocking cradle.

use crate::math::Vec3;
use crate::mesh::{Shading, Surface};

use super::super::bedding::{blanket, tick, tick_top};
use super::super::extent::Extent;
use super::super::form::pad;
use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, straw, wood};
use super::super::piece::Piece;

/// Width of the cradle over its rockers, in metres: the rockers stand out a hand
/// beyond the box each side so it cannot be tipped.
const WIDTH: f64 = 0.62;

/// Length of the cradle, in metres: three feet, for a child up to a year.
const LENGTH: f64 = 0.92;

/// Height of the cradle to the top of its hood, in metres.
const HEIGHT: f64 = 0.72;

/// Width of the box, in metres.
const BOX_WIDTH: f64 = 0.42;

/// Height of the box's floor above the ground, in metres: on the rockers' backs.
const FLOOR: f64 = 0.13;

/// Height of the box's sides above its floor, in metres.
const SIDE: f64 = 0.3;

/// Thickness of the cradle's boards, in metres: three-quarter-inch.
const BOARD: f64 = 0.02;

/// How far the hood covers the cradle from its head, in metres.
const HOOD: f64 = 0.3;

/// A rocker: its thickness along the cradle, its height at its ends and how far its
/// underside rises from the floor at its ends, in metres.
const ROCKER: (f64, f64, f64) = (0.035, 0.12, 0.07);

/// How far in from each end of the cradle a rocker stands, in metres.
const ROCKER_INSET: f64 = 0.14;

/// Strips a rocker's curve is cut into, up close.
const ROCKER_STRIPS: usize = 10;

/// Thickness of the cradle's little tick, in metres.
const TICK: f64 = 0.07;

/// The room a cradle takes.
pub(in crate::furniture) fn cradle_extent() -> Extent {
  Extent::floor(WIDTH, LENGTH, HEIGHT)
}

/// A cradle with its hooded head to the north: a boarded box on two curved rockers,
/// with a tick and a blanket of `blanket_color` in it.
pub(in crate::furniture) fn cradle(kit: &mut Kit, piece: &Piece, blanket_color: [u8; 3]) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let (thickness, height, rise) = ROCKER;

  for end in [-1.0, 1.0] {
    let z = end * (LENGTH / 2.0 - ROCKER_INSET);
    let place = |u: f64, v: f64| Vec3::new((u - 0.5) * WIDTH, 0.0, z + (v - 0.5) * thickness);
    let rocker = pad(
      kit.detail.bands(ROCKER_STRIPS).max(2),
      1,
      |u, v| place(u, v) + Vec3::Y * height,
      |u, v| place(u, v) + Vec3::Y * (rise * (u * 2.0 - 1.0).powi(2)),
    );

    // A rocker is sawn from a plank along its length.
    kit.solid(rocker, &kit.grained(&dark_wood(), Vec3::X), Shading::Flat);
  }

  let inner = LENGTH - BOARD * 2.0;

  kit.worn(
    &wood(),
    [BOX_WIDTH, BOARD, LENGTH],
    Vec3::Y * (FLOOR - BOARD),
  );

  for side in [-1.0, 1.0] {
    kit.worn(
      &wood(),
      [BOARD, SIDE, inner],
      Vec3::new(side * (BOX_WIDTH - BOARD) / 2.0, FLOOR, 0.0),
    );
    // The hood's cheek, over the side at the head end.
    kit.worn(
      &wood(),
      [BOARD, HEIGHT - FLOOR - SIDE - BOARD, HOOD],
      Vec3::new(
        side * (BOX_WIDTH - BOARD) / 2.0,
        FLOOR + SIDE,
        -LENGTH / 2.0 + HOOD / 2.0,
      ),
    );
  }

  kit.worn(
    &wood(),
    [BOX_WIDTH, HEIGHT - FLOOR - BOARD, BOARD],
    Vec3::new(0.0, FLOOR, -(LENGTH - BOARD) / 2.0),
  );
  kit.worn(
    &wood(),
    [BOX_WIDTH, SIDE, BOARD],
    Vec3::new(0.0, FLOOR, (LENGTH - BOARD) / 2.0),
  );
  kit.worn(
    &dark_wood(),
    [BOX_WIDTH, BOARD, HOOD],
    Vec3::new(0.0, HEIGHT - BOARD, -LENGTH / 2.0 + HOOD / 2.0),
  );

  let bedding = BOX_WIDTH - BOARD * 2.0 - BOARD / 2.0;

  tick(
    kit,
    &straw().on(Surface::Cloth),
    [bedding, TICK, inner - BOARD / 2.0],
    Vec3::Y * FLOOR,
    0.0,
  );

  let covered = (inner - HOOD) * COVERED;
  let from = 1.0 - covered / inner;

  blanket(
    kit,
    &cloth(blanket_color),
    (bedding, covered),
    Vec3::new(
      0.0,
      FLOOR + TICK / 2.0,
      (inner - covered) / 2.0 - BOARD / 2.0,
    ),
    0.0,
    |u, v| tick_top(TICK, 0.0, u, from + (1.0 - from) * v).max(TICK * COVERED) - TICK / 2.0,
  );
}

/// The share of the cradle's open length the blanket covers, from the foot; also the
/// least share of the tick's thickness the blanket is drawn over, so it bridges the
/// tick's rounded edge.
const COVERED: f64 = 0.85;
