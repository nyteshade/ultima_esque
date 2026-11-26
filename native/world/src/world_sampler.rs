//! Lookups over a loaded world. Mirrors `createWorldSampler` in
//! `shared/world-sampler.mjs`.

use crate::grid::bilinear_grid;
use crate::grid_axis::GridAxis;
use crate::js_number::{element, round};
use crate::world::{MATERIALS_PER_VERTEX, World};
use crate::world_error::WorldError;

/// The stored blocked value is a byte, and the lookup answers in `[0, 1)`. Same value as
/// `/ 256` in world-sampler.mjs.
const BLOCKED_STEPS: f64 = 256.0;

/// Answers where-am-I questions about a world. All coordinates are in tiles and may be
/// any real number.
///
/// The grid need not be square. Each axis does what the manifest's `wrap` says of it.
/// One that wraps repeats: a whole map along is the same place. One that does not stops
/// at its edges, and beyond either edge the value at that edge holds, however far out
/// (the last vertex of such an axis is `1 / vertices_per_tile` short of the map's far
/// side, and holds from there on). The same as `createWorldSampler`.
#[derive(Debug, Clone, Copy)]
pub struct WorldSampler<'world> {
  /// The grid along a row: its width in vertices, and whether the map wraps east to west.
  across: GridAxis,
  /// The grid from row to row: its height in vertices, and whether the map wraps north to
  /// south.
  down: GridAxis,
  /// Grid vertices along one side of a tile, as the double the arithmetic uses.
  vertices_per_tile: f64,
  /// Ground height per vertex, in tiles above sea level.
  heights: &'world [f32],
  /// Blocked value per vertex.
  blocked: &'world [u8],
  /// Speed class index per vertex.
  speed: &'world [u8],
  /// Four terrain indices per vertex, strongest first.
  material_ids: &'world [u8],
}

impl<'world> WorldSampler<'world> {
  /// Makes the lookups for a loaded world.
  ///
  /// # Errors
  ///
  /// [`WorldError::WrongShape`] when a grid of the world does not hold the vertices its
  /// manifest's sizes call for.
  pub fn new(world: &'world World) -> Result<Self, WorldError> {
    let manifest = &world.manifest;

    Self::from_grids(
      GridAxis {
        size: manifest.vertex_width,
        wraps: manifest.wrap.x,
      },
      GridAxis {
        size: manifest.vertex_height,
        wraps: manifest.wrap.y,
      },
      manifest.vertices_per_tile,
      &world.heights,
      &world.blocked,
      &world.speed,
      &world.material_ids,
    )
  }

  /// Makes the lookups over grids held anywhere, such as a small made-up world in a
  /// test. Each grid is row-major, `across.size` wide and `down.size` high;
  /// `material_ids` holds four entries per vertex.
  ///
  /// # Errors
  ///
  /// [`WorldError::WrongShape`] when a grid does not hold exactly
  /// `across.size * down.size` vertices.
  pub fn from_grids(
    across: GridAxis,
    down: GridAxis,
    vertices_per_tile: u32,
    heights: &'world [f32],
    blocked: &'world [u8],
    speed: &'world [u8],
    material_ids: &'world [u8],
  ) -> Result<Self, WorldError> {
    let vertices = u64::from(across.size) * u64::from(down.size);
    let grids = [
      ("heights", heights.len(), vertices),
      ("blocked values", blocked.len(), vertices),
      ("speed classes", speed.len(), vertices),
      (
        "terrain indices",
        material_ids.len(),
        vertices * u64::from(MATERIALS_PER_VERTEX),
      ),
    ];

    for (what, found, expected) in grids {
      if found as u64 != expected {
        return Err(WorldError::WrongShape {
          what,
          found: found as u64,
          expected,
        });
      }
    }

    Ok(Self {
      across,
      down,
      vertices_per_tile: f64::from(vertices_per_tile),
      heights,
      blocked,
      speed,
      material_ids,
    })
  }

  /// Ground height at a point, in tiles above sea level, blended between the four
  /// vertices around it. NaN when a coordinate is not a number, or is endless on an axis
  /// that wraps.
  pub fn height_at(&self, tx: f64, ty: f64) -> f64 {
    let vpt = self.vertices_per_tile;

    bilinear_grid(self.heights, self.across, self.down, tx * vpt, ty * vpt)
  }

  /// How blocked a point is, in `[0, 1)`, blended between the four vertices around it.
  /// 0.5 or more is blocked. NaN where [`WorldSampler::height_at`] is.
  pub fn blocked_at(&self, tx: f64, ty: f64) -> f64 {
    let vpt = self.vertices_per_tile;

    bilinear_grid(self.blocked, self.across, self.down, tx * vpt, ty * vpt) / BLOCKED_STEPS
  }

  /// Speed class index of the vertex nearest a point: a position in the manifest's
  /// `speed_classes`. `None` when a coordinate is not a number, or is endless on an axis
  /// that wraps, where JavaScript answers `undefined`.
  pub fn speed_class_at(&self, tx: f64, ty: f64) -> Option<u8> {
    element(self.speed, self.nearest(tx, ty))
  }

  /// Strongest terrain index of the vertex nearest a point: a position in the
  /// manifest's `terrains`. `None` where [`WorldSampler::speed_class_at`] is.
  pub fn terrain_at(&self, tx: f64, ty: f64) -> Option<u8> {
    element(
      self.material_ids,
      self.nearest(tx, ty) * f64::from(MATERIALS_PER_VERTEX),
    )
  }

  /// Row-major position of the vertex nearest a point, as the double JavaScript computes.
  /// NaN when a coordinate is not a number, or is endless on an axis that wraps.
  fn nearest(&self, tx: f64, ty: f64) -> f64 {
    let vpt = self.vertices_per_tile;

    self.down.index(round(ty * vpt)) * f64::from(self.across.size)
      + self.across.index(round(tx * vpt))
  }
}
