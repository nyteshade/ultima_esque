//! One terrain chunk's vertices. Mirrors `buildChunkGeometry` in
//! `renderer/terrain/chunk-geometry.js`.

use super::detail_error::detail_error;
use super::detail_index::{COARSER_LEVELS, DETAIL_STRIDES};
use rules::{GroundPalette, ground_color};
use world::World;
use world::js_number::{element, hypot3};
use world::wrap::wrap_index;

use super::chunk_coord::ChunkCoord;
use super::chunk_grid::ChunkGrid;
use super::terrain_vertex::TerrainVertex;
use crate::narrow::narrow;
use crate::render_error::RenderError;

/// A normal is worked out from the heights one vertex either side, a span of this many grid
/// steps. Mirrors `2 * step` in chunk-geometry.js.
const NORMAL_SPAN_STEPS: f64 = 2.0;

/// The ground of one chunk, ready to upload: plain data, built without a GPU.
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkMesh {
  /// The vertices, row by row from the chunk's north-west corner, `vertices_per_side` to a
  /// row. Positions are in meters from that corner.
  pub vertices: Vec<TerrainVertex>,
  /// Height of the lowest vertex, in meters above sea level.
  pub lowest_meters: f32,
  /// Height of the highest vertex, in meters above sea level.
  pub highest_meters: f32,
  /// How far each coarser level of detail strays from these vertices, in meters
  /// ([`detail_error`]), in the order of [`DETAIL_STRIDES`]. Zero for a level the chunk
  /// does not have.
  pub detail_errors_meters: [f32; COARSER_LEVELS],
}

impl ChunkMesh {
  /// Builds one chunk's mesh from the world's height field and materials.
  ///
  /// Heights and normals are read from the whole height field with wrapped lookups, so
  /// neighbouring chunks agree along the row they share, across the wrap seam too.
  ///
  /// # Errors
  ///
  /// [`RenderError::OutsideWorld`] when the world's heights are fewer than its manifest says,
  /// and [`RenderError::Rules`] when its materials are, or name a terrain the palette lacks.
  pub fn build(
    world: &World,
    grid: &ChunkGrid,
    palette: &GroundPalette,
    chunk: ChunkCoord,
  ) -> Result<Self, RenderError> {
    let n = f64::from(grid.vertex_width());
    let side = f64::from(grid.quads_per_side());
    let ts = grid.tile_meters();
    let step = ts / f64::from(grid.vertices_per_tile());
    let row = grid.vertices_per_side();
    let height_at = |position: f64| {
      element(&world.heights, position)
        .map(f64::from)
        .ok_or(RenderError::OutsideWorld {
          what: "height",
          index: position,
          available: world.heights.len(),
        })
    };
    let mut mesh = Self {
      vertices: Vec::new(),
      lowest_meters: f32::INFINITY,
      highest_meters: f32::NEG_INFINITY,
      detail_errors_meters: [0.0; COARSER_LEVELS],
    };

    for j in 0..row {
      for i in 0..row {
        let gx = wrap_index(f64::from(chunk.cx) * side + f64::from(i), n);
        let gy = wrap_index(f64::from(chunk.cy) * side + f64::from(j), n);
        let vertex = gy * n + gx;
        let height = height_at(vertex)? * ts;
        let west = height_at(gy * n + wrap_index(gx - 1.0, n))?;
        let east = height_at(gy * n + wrap_index(gx + 1.0, n))?;
        let north = height_at(wrap_index(gy - 1.0, n) * n + gx)?;
        let south = height_at(wrap_index(gy + 1.0, n) * n + gx)?;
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
        let cover = ground_color(world, palette, vertex, height, f64::from(normal[1]))?;
        let height = narrow(height);

        mesh.lowest_meters = mesh.lowest_meters.min(height);
        mesh.highest_meters = mesh.highest_meters.max(height);
        mesh.vertices.push(TerrainVertex {
          position: [
            narrow(f64::from(i) * step),
            height,
            narrow(f64::from(j) * step),
          ],
          normal,
          color: cover.color.map(narrow),
          surface: cover.surface.map(narrow),
        });
      }
    }

    let heights: Vec<f32> = mesh
      .vertices
      .iter()
      .map(|vertex| vertex.position[1])
      .collect();

    mesh.detail_errors_meters =
      DETAIL_STRIDES.map(|stride| detail_error(&heights, row as usize, stride as usize));

    Ok(mesh)
  }
}
