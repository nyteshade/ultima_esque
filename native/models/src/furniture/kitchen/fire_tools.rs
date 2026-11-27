//! A broom and the fire irons, leaning in a corner.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::lathe;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{iron, pale_wood, straw};
use super::super::piece::Piece;

/// Width of the group along the wall, in metres.
const WIDTH: f64 = 0.62;

/// How far its feet stand out from the wall, in metres.
const DEPTH: f64 = 0.3;

/// Height of the broom's handle where it rests on the wall, in metres: a besom is
/// four and a half feet long.
const HEIGHT: f64 = 1.35;

/// Radius of the broom's handle, in metres: an inch of ash.
const HANDLE: f64 = 0.014;

/// The besom's head of birch twigs: its radius at the binding, at its spread end, and
/// its length up the handle, in metres.
const HEAD: (f64, f64, f64) = (0.04, 0.11, 0.42);

/// Sides of the besom's head up close.
const HEAD_SIDES: usize = 10;

/// Half the thickness of the irons' bars, in metres: half-inch square stock.
const BAR: f64 = 0.008;

/// Sides of a bar: forged square stock, at every level.
const BAR_SIDES: usize = 4;

/// Height the three irons reach up the wall, in metres: two and a half feet, to keep
/// a hand out of the fire.
const IRONS: f64 = 0.78;

/// Where the poker, the tongs and the shovel stand, in metres east of the middle.
const IRONS_AT: [f64; 3] = [0.02, 0.13, 0.25];

/// The shovel's blade: its width, length and thickness, in metres.
const BLADE: [f64; 3] = [0.11, 0.15, 0.006];

/// How far apart the two legs of the tongs stand at the floor, in metres.
const TONGS_SPREAD: f64 = 0.03;

/// Where the broom stands, in metres east of the middle.
const BROOM_AT: f64 = -0.18;

/// The room a broom and fire irons take.
pub(in crate::furniture) fn fire_tools_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT)
}

/// A besom, a poker, a pair of tongs and an ash shovel leaning on the wall to the
/// north.
pub(in crate::furniture) fn fire_tools(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.block(&straw(), [HEAD.1 * 2.0, HEAD.2, DEPTH], Vec3::X * BROOM_AT);
    kit.block(
      &pale_wood(),
      [HANDLE * 2.0, piece.extent().height, HANDLE * 2.0],
      Vec3::X * BROOM_AT,
    );

    return;
  }

  let (wall, out) = (-DEPTH / 2.0, DEPTH / 2.0);
  // A thing that leans from the floor at `foot_z` up to the wall at `top`, as a place
  // along it.
  let lean = |x: f64, foot_z: f64, top: f64, rest: f64| {
    move |share: f64| Vec3::new(x, top * share, foot_z + (wall + rest - foot_z) * share)
  };
  let broom = lean(BROOM_AT, out - HEAD.1, HEIGHT - HANDLE, HANDLE);

  kit.bar(
    &pale_wood(),
    broom(HEAD.2 / HEIGHT / 2.0),
    broom(1.0),
    HANDLE,
    BAR_SIDES * 2,
  );

  // The head of twigs: bound tight at the handle, spreading to the floor.
  let head = lathe(
    &[
      (HEAD.1, 0.0),
      (HEAD.0, HEAD.2 * BOUND),
      (HEAD.0 * BOUND, HEAD.2),
    ],
    // Never fewer: a head of five sides covers a fifth less floor than a round one.
    kit.fair_sides(HEAD_SIDES).max(HEAD_SIDES),
  )
  .placed(&crate::math::Frame::along(
    (broom(1.0) - broom(0.0)).unit_or(Vec3::Y),
    broom(0.0) + Vec3::Y * HEAD.1 * HEAD_LIFT,
  ));

  kit.solid(head, &straw(), Shading::Soft);

  for (at, x) in IRONS_AT.into_iter().enumerate() {
    let iron_at = lean(x, out - BAR * 2.0, IRONS - BAR, BAR);

    match at {
      0 => kit.bar(&iron(), iron_at(BAR / IRONS), iron_at(1.0), BAR, BAR_SIDES),
      1 => {
        for side in [-1.0, 1.0] {
          kit.bar(
            &iron(),
            iron_at(BAR / IRONS) + Vec3::X * (side * TONGS_SPREAD / 2.0),
            iron_at(1.0),
            BAR,
            BAR_SIDES,
          );
        }
      }
      _ => {
        kit.bar(
          &iron(),
          iron_at(BLADE[1] / IRONS),
          iron_at(1.0),
          BAR,
          BAR_SIDES,
        );
        kit.worn_placed(
          &iron(),
          // The placement's own x lies across the wall, so the blade's width is its z.
          [BLADE[2], BLADE[1], BLADE[0]],
          &crate::math::Frame::along(
            (iron_at(1.0) - iron_at(0.0)).unit_or(Vec3::Y),
            iron_at(BAR / IRONS),
          ),
        );
      }
    }
  }
}

/// How far up the besom's head its binding is, as a share of its length; also how
/// much thinner the head is above the binding than at it.
const BOUND: f64 = 0.8;

/// How far the middle of the head's spread end is lifted off the floor, in its own
/// radii: the leaning head rests on its lower edge.
const HEAD_LIFT: f64 = 0.35;
