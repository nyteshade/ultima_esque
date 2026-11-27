//! A smith's great bellows on its frame.

use crate::math::Vec3;
use crate::mesh::Shading;

use super::super::extent::Extent;
use super::super::form::pad;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, leather, rope, wood};

/// Length of the bellows' boards, in metres: five feet. A smith's great bellows were
/// four to six feet long, worked by a pole overhead.
const LENGTH: f64 = 1.5;

/// Half the greatest width of the boards, in metres.
const HALF_WIDTH: f64 = 0.36;

/// Height of the middle of the bellows, in metres: its nozzle level with the fire bed
/// of a forge, 0.8 m.
const HEIGHT: f64 = 0.8;

/// How far apart the boards stand at their wide end when the bag is half full, in
/// metres.
const GAPE: f64 = 0.36;

/// Thickness of a board, in metres.
const BOARD: f64 = 0.03;

/// The nozzle: its length and its radius at the bag and at its mouth, in metres.
const NOZZLE: (f64, f64, f64) = (0.3, 0.04, 0.022);

/// Sides of the nozzle up close.
const NOZZLE_SIDES: usize = 10;

/// Squares the boards and the bag are cut into along and across, up close.
const SQUARES: (usize, usize) = (14, 8);

/// How far the folds of the bag stand out, in metres.
const FOLD: f64 = 0.02;

/// Side of the frame's posts, in metres.
const POST: f64 = 0.08;

/// Height of the frame's posts, in metres: they carry the rocking pole over the
/// smith's head.
const FRAME_HEIGHT: f64 = 1.9;

/// Radius of the rocking pole, in metres.
const POLE: f64 = 0.025;

/// Sides of the pole up close.
const POLE_SIDES: usize = 8;

/// Half the thickness of the rope from the pole to the upper board, as it is drawn.
const ROPE: f64 = 0.008;

/// The room a bellows takes.
pub(in crate::furniture) fn bellows_extent() -> Extent {
  Extent::floor(LENGTH + NOZZLE.0, HALF_WIDTH * 2.0, FRAME_HEIGHT + POLE)
}

/// A great bellows, its nozzle to the west: two pear-shaped boards with a bag of
/// folded leather between them, an iron nozzle, a frame of two posts and a cross
/// bearer, and a rocking pole with a rope down to the upper board.
pub(in crate::furniture) fn bellows(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(
      &leather(),
      [LENGTH, GAPE, HALF_WIDTH * 2.0],
      Vec3::new(NOZZLE.0 / 2.0, HEIGHT - GAPE / 2.0, 0.0),
    );

    return;
  }

  let west = -(LENGTH + NOZZLE.0) / 2.0;
  let neck = west + NOZZLE.0;
  // Half the width of a board at a share of its length from the neck: a pear, narrow
  // at the neck and round at the far end.
  let half_width = |u: f64| HALF_WIDTH * (u.powf(PEAR) * (1.0 - u.powi(8))).max(NECK_SHARE);
  // How far above or below the middle a board lies: hinged at the neck.
  let gape = |u: f64| NOZZLE.1 + (GAPE / 2.0 - NOZZLE.1) * u;
  let (columns, rows) = (
    kit.detail.bands(SQUARES.0).max(3),
    kit.detail.bands(SQUARES.1).max(2),
  );
  let board = |side: f64, lift: f64| {
    move |u: f64, v: f64| {
      Vec3::new(
        neck + LENGTH * u,
        HEIGHT + side * (gape(u) + lift),
        (v * 2.0 - 1.0) * half_width(u),
      )
    }
  };

  for side in [-1.0, 1.0] {
    kit.solid(
      pad(columns, rows, board(side, BOARD), board(side, 0.0)),
      // Each board is cut along its length, from nozzle to handle.
      &kit.grained(&wood(), Vec3::X),
      Shading::Flat,
    );
  }

  // The bag: leather from board to board, set in from their edges, with two ribs
  // where its folds stand out.
  if kit.shows(GAPE) {
    let within = |inset: f64, height: f64| {
      move |u: f64, v: f64| {
        let along = INSET + (1.0 - INSET * 2.0) * u;

        Vec3::new(
          neck + LENGTH * along,
          HEIGHT + height * gape(along),
          (v * 2.0 - 1.0) * half_width(along) * (1.0 - inset),
        )
      }
    };

    kit.solid(
      pad(
        columns,
        rows,
        within(INSET * 2.0, 1.0),
        within(INSET * 2.0, -1.0),
      ),
      &leather(),
      Shading::Soft,
    );

    if kit.shows(FOLD) {
      for rib in RIBS {
        kit.solid(
          pad(
            columns,
            rows,
            within(INSET, rib + RIB),
            within(INSET, rib - RIB),
          ),
          &leather().toned(RIB_TONE),
          Shading::Soft,
        );
      }
    }
  }

  kit.rod(
    &iron(),
    Vec3::new(neck + NOZZLE.1, HEIGHT, 0.0),
    Vec3::new(west, HEIGHT, 0.0),
    (NOZZLE.1, NOZZLE.2),
    NOZZLE_SIDES,
  );

  // The frame: a post each side of the bag at its middle, a bearer under the lower
  // board, and the rocking pole over the top.
  let frame_x = neck + LENGTH * FRAME_AT;
  let post_z = HALF_WIDTH - POST / 2.0;

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [POST, FRAME_HEIGHT - POLE, POST],
      Vec3::new(frame_x, 0.0, side * post_z),
    );
  }

  for y in [
    HEIGHT - gape(FRAME_AT) - BOARD - POST,
    FRAME_HEIGHT - POLE - POST,
  ] {
    kit.worn(
      &dark_wood(),
      [POST, POST, post_z * 2.0],
      Vec3::new(frame_x, y, 0.0),
    );
  }

  let tip = Vec3::new(neck + LENGTH - POLE, FRAME_HEIGHT, 0.0);

  kit.bar(
    &wood(),
    Vec3::new(neck + POLE, FRAME_HEIGHT, 0.0),
    tip,
    POLE,
    POLE_SIDES,
  );
  kit.bar(
    &rope(),
    tip,
    Vec3::new(tip.x, HEIGHT + gape(1.0) + BOARD, 0.0),
    ROPE,
    ROPE_SIDES,
  );
}

/// How the boards' width grows from the neck: the power of the share of their length.
/// A half makes the pear's shoulder.
const PEAR: f64 = 0.5;

/// The least width of the boards, at the neck, as a share of their greatest.
const NECK_SHARE: f64 = 0.12;

/// Where along the boards the frame stands, as a share of their length from the neck.
const FRAME_AT: f64 = 0.45;

/// Sides of the rope: square at every level.
const ROPE_SIDES: usize = 4;

/// How far the bag is set in from the boards' edge, as a share of their size; its
/// folds stand half as far in.
const INSET: f64 = 0.04;

/// Where the bag's two ribs lie between the boards, as shares of the gape from the
/// middle (-1 at the lower board, 1 at the upper).
const RIBS: [f64; 2] = [-0.33, 0.33];

/// Half the height of a rib, as the same share.
const RIB: f64 = 0.08;

/// How much darker the ribs are than the bag: the worn outside of each fold.
const RIB_TONE: f64 = 0.8;
