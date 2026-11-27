//! A coffer: the boarded, iron-bound box every chest here is.

use std::f64::consts::PI;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::{prism, tube};

use super::super::across::Across;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, wood};

/// How far the iron straps stand proud of the wood, in metres: a strap an eighth of an
/// inch thick, drawn a little full so its edge takes the light.
pub(in crate::furniture) const STRAP_PROUD: f64 = 0.005;

/// Width of an iron strap, in metres: two inches.
const STRAP_WIDTH: f64 = 0.05;

/// Thickness of the coffer's boards, in metres: inch oak.
const BOARD: f64 = 0.025;

/// Width of one board of its front, in metres: two boards make a chest's side.
const BOARD_WIDTH: f64 = 0.2;

/// How far the coffer's corner stiles lift it off the floor, in metres: clear of damp.
const FEET: f64 = 0.04;

/// Width of a corner stile, in metres.
const STILE: f64 = 0.06;

/// How many flat pieces a domed lid's curve is cut into, up close.
const LID_BANDS: usize = 10;

/// The lock plate: its width, height and thickness, in metres.
pub(in crate::furniture) const LOCK: [f64; 3] = [0.09, 0.11, 0.008];

/// The hasp that falls from the lid over the lock: its width and thickness, in metres.
const HASP: (f64, f64) = (0.03, 0.006);

/// A drop handle on each end: half its width, its drop and the radius of its bar, in
/// metres.
const HANDLE: (f64, f64, f64) = (0.07, 0.05, 0.007);

/// Sides of a handle's bar up close.
const HANDLE_SIDES: usize = 6;

/// A boarded coffer and how it is bound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::furniture) struct Coffer {
  /// Its width, height and depth over everything, in metres.
  pub(in crate::furniture) size: [f64; 3],
  /// How high its lid rises over its body, in metres: a hand's breadth or more is a
  /// domed lid, a board's thickness a flat one.
  pub(in crate::furniture) lid_rise: f64,
  /// How many iron straps bind it, spread along its length.
  pub(in crate::furniture) straps: usize,
  /// How many locks it has.
  pub(in crate::furniture) locks: usize,
}

impl Coffer {
  /// The size of the coffer's wooden body, inside its straps, locks and handles.
  fn body(&self) -> (f64, f64) {
    (
      self.size[0] - (HANDLE.2 * 2.0 + STRAP_PROUD) * 2.0,
      self.size[2] - (STRAP_PROUD + LOCK[2]) * 2.0,
    )
  }

  /// Height of the top of the coffer's body, where its lid sits.
  fn rim(&self) -> f64 {
    self.size[1] - self.lid_rise - STRAP_PROUD
  }

  /// Builds the coffer about the origin, its front to the south.
  pub(in crate::furniture) fn build(&self, kit: &mut Kit) {
    let (width, depth) = self.body();
    let rim = self.rim();
    let body = rim - FEET;

    // Four corner stiles that run down to be its feet, and boards between them.
    for side in [-1.0, 1.0] {
      for end in [-1.0, 1.0] {
        kit.worn(
          &dark_wood(),
          [STILE, rim, STILE],
          Vec3::new(
            side * (width - STILE) / 2.0,
            0.0,
            end * (depth - STILE) / 2.0,
          ),
        );
      }

      kit.planks(
        &wood(),
        [width - STILE * 2.0, body, BOARD],
        Vec3::new(0.0, FEET, side * (depth - BOARD) / 2.0),
        Across::Y,
        BOARD_WIDTH,
      );
      kit.planks(
        &wood(),
        [BOARD, body, depth - STILE * 2.0],
        Vec3::new(side * (width - BOARD) / 2.0, FEET, 0.0),
        Across::Y,
        BOARD_WIDTH,
      );
    }

    // The floor and the dark inside, as one box within the boards.
    kit.block(
      &dark_wood(),
      [width - BOARD, body - BOARD, depth - BOARD],
      Vec3::Y * FEET,
    );
    self.lid(kit, &wood(), width, depth, 0.0);

    // The straps and locks are a third of what the coffer shows, and are kept at every
    // level that builds it: left out, the coffer paled to its bare boards.
    for strap in 0..self.straps {
      let x = (width - STILE * 2.0 - STRAP_WIDTH)
        * ((real(strap) + 0.5) / real(self.straps) - 0.5)
        * STRAP_SPREAD;

      kit.block(
        &iron(),
        [STRAP_WIDTH, body, depth + STRAP_PROUD * 2.0],
        Vec3::new(x, FEET, 0.0),
      );
      self.lid(kit, &iron(), STRAP_WIDTH, depth + STRAP_PROUD * 2.0, x);
    }

    for lock in 0..self.locks {
      let x = width * LOCK_SPREAD * (real(lock) - real(self.locks - 1) / 2.0);
      let front = depth / 2.0 + STRAP_PROUD;

      kit.block(
        &iron(),
        LOCK,
        Vec3::new(
          x,
          rim - LOCK[1] * LOCK_BELOW_LID,
          front + LOCK[2] / 2.0 - STRAP_PROUD,
        ),
      );
      kit.block(
        &iron(),
        [HASP.0, LOCK[1] / 2.0 + STRAP_PROUD, HASP.1],
        Vec3::new(
          x,
          rim - LOCK[1] / 2.0,
          front + LOCK[2] - HASP.1 / 2.0 - STRAP_PROUD,
        ),
      );
    }

    if !kit.shows(HANDLE.1) {
      return;
    }

    for side in [-1.0, 1.0] {
      let out = side * (width / 2.0 + HANDLE.2);
      let y = FEET + body * HANDLE_AT;
      let path = [
        (Vec3::new(out, y, -HANDLE.0), HANDLE.2),
        (
          Vec3::new(out, y - HANDLE.1, -HANDLE.0 * HANDLE_BOW),
          HANDLE.2,
        ),
        (
          Vec3::new(out, y - HANDLE.1, HANDLE.0 * HANDLE_BOW),
          HANDLE.2,
        ),
        (Vec3::new(out, y, HANDLE.0), HANDLE.2),
      ];

      kit.solid(
        tube(&path, kit.fair_sides(HANDLE_SIDES)),
        &iron(),
        Shading::Soft,
      );
    }
  }

  /// A length of the lid, or of a strap over it: `width` metres long about `x`, `depth`
  /// from front to back, domed or flat as the coffer's lid is.
  fn lid(&self, kit: &mut Kit, paint: &crate::mesh::Paint, width: f64, depth: f64, x: f64) {
    let rim = self.rim();
    let proud = (depth - self.body().1) / 2.0;
    let rise = self.lid_rise + proud;
    let bands = kit.detail.bands(LID_BANDS).max(2);
    // The lid's end: half an ellipse over the body, or a board for a flat lid.
    let outline: Vec<(f64, f64)> = if self.lid_rise > BOARD * 2.0 {
      (0..=bands)
        .map(|at| {
          let angle = PI * real(at) / real(bands);

          (depth / 2.0 * angle.cos(), rise * angle.sin())
        })
        .collect()
    } else {
      vec![
        (depth / 2.0, 0.0),
        (depth / 2.0, rise),
        (-depth / 2.0, rise),
        (-depth / 2.0, 0.0),
      ]
    };

    kit.solid(
      prism(
        &outline,
        Vec3::new(x - width / 2.0, rim, 0.0),
        Vec3::new(x + width / 2.0, rim, 0.0),
        Vec3::Y,
      ),
      // The lid's boards run from end to end.
      &kit.grained(paint, Vec3::X),
      Shading::Soft,
    );
  }
}

/// How far toward the ends the straps are spread, as a share of an even spacing: a
/// little wider, so the end straps sit near the corners.
const STRAP_SPREAD: f64 = 1.15;

/// How far apart two locks are, as a share of the coffer's width.
const LOCK_SPREAD: f64 = 0.36;

/// How far below the lid the lock plate's foot hangs, in its own heights.
const LOCK_BELOW_LID: f64 = 1.15;

/// How far up the body the handles are fixed, as a share of its height.
const HANDLE_AT: f64 = 0.7;

/// How much narrower a drop handle is at its grip than at its eyes.
const HANDLE_BOW: f64 = 0.8;
