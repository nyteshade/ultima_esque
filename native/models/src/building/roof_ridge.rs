//! The ridge of a tiled, slated or shingled roof: a row of half-round ridge tiles.

use std::f64::consts::PI;

use crate::detail::Detail;
use crate::mesh::{Mesh, Shading};
use crate::number::{nearest, real};

use super::building_plan::BuildingPlan;
use super::gable_frame::GableFrame;
use super::lay::{Tones, vary};
use super::materials::laid_block;

/// Length of one ridge tile, in metres: 13 inches, the old half-round "hog-back".
const RIDGE_TILE: f64 = 0.33;

/// Half the width of a ridge tile, in metres: it laps 5 inches down each slope.
const RIDGE_HALF_WIDTH: f64 = 0.13;

/// The gap between two ridge tiles, in metres: a mortar joint, struck back.
const RIDGE_JOINT: f64 = 0.012;

/// How many flat faces the round of a ridge tile has up close.
const RIDGE_FACES: usize = 6;

/// How much darker and lighter than the roof a ridge tile may be, as factors.
const RIDGE_TONES: (f64, f64) = (0.78, 1.0);

/// Mixed into the seed for the ridge's tones.
const RIDGE_SEED: u32 = 0x7269_6467;

impl BuildingPlan {
  /// A row of ridge tiles along a gabled roof whose covering's top meets `top` metres
  /// above the eaves at the ridge, each tile `height` metres tall over that. From
  /// farther off the row is one bar.
  pub(super) fn ridge_tiles(
    &self,
    frame: &GableFrame,
    top: f64,
    height: f64,
    detail: Detail,
  ) -> Mesh {
    let mut mesh = Mesh::new();
    let foot = top - RIDGE_HALF_WIDTH * frame.slope();
    let faces = detail.sides(RIDGE_FACES).max(2);
    let outline: Vec<(f64, f64)> = (0..=faces)
      .map(|face| {
        let angle = PI * real(face) / real(faces);

        (
          -RIDGE_HALF_WIDTH * angle.cos(),
          foot + (top + height - foot) * angle.sin(),
        )
      })
      .collect();
    let half = frame.half_roof();
    // A wooden ridge board or capping runs along the ridge.
    let paint = self.materials.roof.along(frame.along);

    if !detail.shows(RIDGE_JOINT) {
      mesh.add(
        &frame.bar(&outline, -half, half),
        &paint.toned((RIDGE_TONES.0 + RIDGE_TONES.1) / 2.0),
        Shading::Soft,
      );

      return mesh;
    }

    let tiles = nearest(half * 2.0 / RIDGE_TILE).max(1);
    let mut tones = Tones::new(RIDGE_TONES);

    for tile in 0..tiles {
      let (from, to) = (
        -half + half * 2.0 * real(tile) / real(tiles),
        -half + half * 2.0 * real(tile + 1) / real(tiles),
      );

      tones.put(
        &frame.bar(&outline, from + RIDGE_JOINT / 2.0, to - RIDGE_JOINT / 2.0),
        vary(RIDGE_SEED, tile, 0),
      );
    }

    // Each ridge tile is laid on its own, with its own joints.
    tones.paint(&mut mesh, &laid_block(&paint), Shading::Soft);
    mesh
  }
}
