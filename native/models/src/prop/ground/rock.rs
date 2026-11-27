//! Rocks and boulders: `rock_a`, `rock_b` and `boulder_a`.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::model::{Collider, Model};
use crate::number::{nearest, real};
use crate::prop::Prop;

use super::dice::Dice;
use super::parts::Parts;
use super::rock_look::RockLook;
use super::stone::{Stone, StoneLook, stone};
use super::stone_paint::paint_stone;

/// Height of the largest chip fallen from a boulder, as a share of the boulder's.
const CHIP_SHARE: f64 = 0.16;

/// The smallest chip, as a share of the largest.
const SMALLEST_CHIP: f64 = 0.5;

/// How far out a chip lies, as a multiple of the boulder's half width: at its foot or a
/// step away.
const CHIP_REACH: (f64, f64) = (1.0, 1.35);

/// Squares round a chip, as a share of those round its boulder.
const CHIP_GRID_SHARE: f64 = 0.2;

/// Squares round a stone's stand-in on the horizon: two to a face of the cube it is cut
/// from, 48 triangles, the fewest that still show which way it is long.
const HORIZON_GRID: usize = 8;

/// How much one rock's size differs from another's, as a share either way. Small,
/// because a prop record's own scale already varies it widely.
const SIZE_SPREAD: f64 = 0.06;

/// Sets a rock's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 503;

/// How many squares round a stone of `near` up close is built with at a level of detail.
pub(super) fn grid(near: usize, detail: Detail) -> usize {
  if detail.lod == Lod::Horizon {
    HORIZON_GRID
  } else {
    detail.sides(near).max(HORIZON_GRID)
  }
}

/// A rock: a stone broken into faces, bedded and weathered, with the chips that have
/// fallen from it if it is a boulder.
pub(super) fn rock(look: &RockLook, prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = look.size.reference_height * dice.between(1.0 - SIZE_SPREAD, 1.0 + SIZE_SPREAD);
  let around = grid(look.stone.grid, detail);
  let shaped = stone(
    &StoneLook {
      height,
      ..look.stone
    },
    around,
    &mut dice,
  );

  paint_stone(&mut parts, &shaped, &look.tones, &mut dice);

  // The chips draw from their own run, so every level of detail has the same boulder.
  let mut scatter = Dice::new(prop.seed(), SALT + 1);

  for _ in 0..look.chips {
    let turn = scatter.angle();
    let size = height * CHIP_SHARE * scatter.between(SMALLEST_CHIP, 1.0);
    let reach = look.stone.half_width * scatter.between(CHIP_REACH.0, CHIP_REACH.1);
    let chip = stone(
      &StoneLook {
        half_width: size,
        half_depth: size * scatter.between(SMALLEST_CHIP, 1.0),
        height: size,
        cracks: 0,
        ..look.stone
      },
      nearest(real(around) * CHIP_GRID_SHARE).max(HORIZON_GRID),
      &mut scatter,
    );

    // A chip is kept at every rung short of the horizon, however small: left out
    // where it falls under the smallest thing a rung shows, it took the boulder's
    // outline in by most of a metre between two rungs. On the horizon, where the box
    // may move by a cell of half a metre, only those that still show stay.
    if detail.lod != Lod::Horizon || detail.shows(size) {
      let moved = Stone {
        shape: chip
          .shape
          .moved(Vec3::new(turn.cos() * reach, 0.0, turn.sin() * reach)),
        ..chip
      };

      paint_stone(&mut parts, &moved, &look.tones, &mut scatter);
    }
  }

  let mut model = parts.built(height);

  if let Some(girth) = look.girth {
    model
      .colliders
      .push(Collider::round(0.0, 0.0, girth, height));
  }

  model
}
