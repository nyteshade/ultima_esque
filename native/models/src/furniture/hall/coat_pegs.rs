//! A rail of pegs on a wall, with a cloak hung on it.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::{real, whole};

use super::super::extent::{Extent, Standing};
use super::super::form::draped;
use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, wood};
use super::super::piece::Piece;

/// Height of the pegs above the floor, in metres: 1.65, a raised hand's reach.
const HEIGHT: f64 = 1.65;

/// The rail the pegs are driven into: its height and thickness, in metres.
const RAIL: (f64, f64) = (0.09, 0.022);

/// How far apart the pegs are along the rail, in metres: a cloak's shoulder.
const PITCH: f64 = 0.22;

/// A peg: its radius and how far it stands out from the rail, in metres. A turned oak
/// pin three quarters of an inch thick.
const PEG: (f64, f64) = (0.011, 0.085);

/// How far a peg's tip is lifted above its root, in metres: pegs are driven sloping
/// up so nothing slides off.
const PEG_LIFT: f64 = 0.025;

/// Sides of a peg up close.
const PEG_SIDES: usize = 8;

/// The cloak: its width at the peg and at its hem, and its length, in metres. A
/// knee-length riding cloak hung by its neck.
const CLOAK: (f64, f64, f64) = (0.1, 0.5, 1.05);

/// How deep the cloak's folds are at its hem, in metres.
const CLOAK_FOLD: f64 = 0.03;

/// How many folds the cloak hangs in.
const CLOAK_FOLDS: f64 = 3.0;

/// Squares the cloak is cut into across and down, up close.
const CLOAK_SQUARES: (usize, usize) = (12, 8);

/// Depth of the room the pegs and the cloak take off the wall, in metres.
const DEPTH: f64 = RAIL.1 + PEG.1 + CLOAK_FOLD;

/// The room a rail of pegs `width` metres long takes.
pub(in crate::furniture) fn coat_pegs_extent(width: f64) -> Extent {
  Extent::floor(width, DEPTH, HEIGHT + RAIL.0 / 2.0).standing(Standing::Wall)
}

/// A rail of pegs `width` metres long on the wall to the north, with a cloak of
/// `cloak` hanging from one of them.
pub(in crate::furniture) fn coat_pegs(kit: &mut Kit, piece: &Piece, width: f64, cloak: [u8; 3]) {
  let wall = -piece.extent().half_depth;
  let rail_front = wall + RAIL.1;

  kit.worn(
    &dark_wood(),
    [width, RAIL.0, RAIL.1],
    Vec3::new(0.0, HEIGHT - RAIL.0 / 2.0, wall + RAIL.1 / 2.0),
  );

  let pegs = whole((width - PITCH / 2.0) / PITCH).max(1);
  let peg_x = |peg: usize| PITCH * (real(peg) - real(pegs - 1) / 2.0);

  if kit.shows(PEG.1) {
    for peg in 0..pegs {
      let root = Vec3::new(peg_x(peg), HEIGHT - PEG_LIFT / 2.0, rail_front);

      kit.bar(
        &wood(),
        root,
        root + Vec3::new(0.0, PEG_LIFT - PEG.0, PEG.1 - PEG.0),
        PEG.0,
        PEG_SIDES,
      );
    }
  }

  // The cloak hangs from the second peg, or the only one.
  let hung_x = peg_x(1.min(pegs - 1));
  let (neck, hem, length) = CLOAK;
  let hem = hem.min(width);
  let (across, down) = if kit.is_stand_in() {
    (1, 1)
  } else {
    (
      kit.detail.bands(CLOAK_SQUARES.0).max(2),
      kit.detail.bands(CLOAK_SQUARES.1),
    )
  };
  let shape = draped(across, down, |u, v| {
    let half = (neck + (hem - neck) * v.sqrt()) / 2.0;
    let x = (hung_x + (u * 2.0 - 1.0) * half).clamp(-width / 2.0, width / 2.0);
    let fold = (u * CLOAK_FOLDS * TAU).cos() * CLOAK_FOLD / 2.0 * v;

    Vec3::new(
      x,
      HEIGHT - length * v,
      rail_front + PEG.1 * (1.0 - v * CLOAK_SETTLES) + CLOAK_FOLD / 2.0 + fold,
    )
  });

  kit.sheet(shape, &cloth(cloak), Shading::Soft);
}

/// How far the cloak falls back toward the wall from the peg's tip to its hem, as a
/// share of the peg's reach.
const CLOAK_SETTLES: f64 = 0.6;
