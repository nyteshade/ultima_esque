//! One vertex of the ground as every mesh of it is built: whole chunks and the horizon.
//! Mirrors the vertex loop of `buildChunkGeometry` in `renderer/terrain/chunk-geometry.js`.

use rules::{GroundPalette, ground_color};
use world::World;
use world::js_number::{element, hypot3};
use world::wrap::wrap_index;

use super::chunk_grid::ChunkGrid;
use super::terrain_vertex::TerrainVertex;
use crate::narrow::narrow;
use crate::render_error::RenderError;

/// A normal is worked out from the heights one vertex either side, a span of this many grid
/// steps. Mirrors `2 * step` in chunk-geometry.js.
const NORMAL_SPAN_STEPS: f64 = 2.0;

/// What the ground's vertices are read from: a world's height field and materials, cut into
/// chunks as a grid says, coloured by a palette. Every mesh of the ground asks this for its
/// vertices, so a vertex that two meshes share is the very same in both.
pub(crate) struct GroundVertices<'world> {
  /// The world read.
  world: &'world World,
  /// The ground's colours.
  palette: &'world GroundPalette,
  /// Side of the world's vertex grid, in vertices.
  n: f64,
  /// Side of one tile, in meters.
  ts: f64,
  /// Distance between two neighbouring vertices of the grid, in meters.
  step: f64,
}

impl<'world> GroundVertices<'world> {
  /// The vertices of `world`'s ground as `grid` cuts it, coloured by `palette`.
  pub(crate) fn new(
    world: &'world World,
    grid: &ChunkGrid,
    palette: &'world GroundPalette,
  ) -> Self {
    let ts = grid.tile_meters();

    Self {
      world,
      palette,
      n: f64::from(grid.vertex_width()),
      ts,
      step: ts / f64::from(grid.vertices_per_tile()),
    }
  }

  /// The height of the vertex at `position` of the world's grid, in tiles above sea level.
  fn height_at(&self, position: f64) -> Result<f64, RenderError> {
    element(&self.world.heights, position)
      .map(f64::from)
      .ok_or(RenderError::OutsideWorld {
        what: "height",
        index: position,
        available: self.world.heights.len(),
      })
  }

  /// The height of the vertex `x` across and `y` down the world's grid, in meters above sea
  /// level; both wrap.
  pub(crate) fn height_meters(&self, x: f64, y: f64) -> Result<f64, RenderError> {
    let (gx, gy) = (wrap_index(x, self.n), wrap_index(y, self.n));

    Ok(self.height_at(gy * self.n + gx)? * self.ts)
  }

  /// The vertex `x` across and `y` down the world's grid, which wrap, set `local[0]` grid
  /// steps east and `local[1]` south of the north-west corner of the mesh that holds it.
  ///
  /// Its height and normal are read from the whole height field with wrapped lookups, so
  /// meshes that share it agree on it, across the wrap seam too.
  ///
  /// # Errors
  ///
  /// [`RenderError::OutsideWorld`] when the world's heights are fewer than its manifest
  /// says, and [`RenderError::Rules`] when its materials are, or name a terrain the palette
  /// lacks.
  pub(crate) fn at(&self, x: f64, y: f64, local: [u32; 2]) -> Result<TerrainVertex, RenderError> {
    let (n, ts, step) = (self.n, self.ts, self.step);
    let gx = wrap_index(x, n);
    let gy = wrap_index(y, n);
    let vertex = gy * n + gx;
    let height = self.height_at(vertex)? * ts;
    let west = self.height_at(gy * n + wrap_index(gx - 1.0, n))?;
    let east = self.height_at(gy * n + wrap_index(gx + 1.0, n))?;
    let north = self.height_at(wrap_index(gy - 1.0, n) * n + gx)?;
    let south = self.height_at(wrap_index(gy + 1.0, n) * n + gx)?;
    let nx = (west - east) * ts;
    let ny = NORMAL_SPAN_STEPS * step;
    let nz = (north - south) * ts;
    let length = hypot3(nx, ny, nz);
    let normal = [
      narrow(nx / length),
      narrow(ny / length),
      narrow(nz / length),
    ];
    // The colour rule is given the normal's vertical part as the vertex buffer holds it,
    // a 32-bit float, as chunk-geometry.js reads it back out of its `Float32Array`.
    let cover = ground_color(
      self.world,
      self.palette,
      vertex,
      height,
      f64::from(normal[1]),
    )?;
    let height = narrow(height);

    Ok(TerrainVertex {
      position: [
        narrow(f64::from(local[0]) * step),
        height,
        narrow(f64::from(local[1]) * step),
      ],
      normal,
      color: cover.color.map(narrow),
      surface: cover.surface.map(narrow),
    })
  }
}
