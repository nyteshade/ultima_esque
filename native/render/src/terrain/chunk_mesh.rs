//! One terrain chunk's vertices. Mirrors `buildChunkGeometry` in
//! `renderer/terrain/chunk-geometry.js`.

use super::detail_error::detail_error;
use super::detail_index::{COARSER_LEVELS, DETAIL_STRIDES};
use rules::GroundPalette;
use world::World;

use super::chunk_coord::ChunkCoord;
use super::chunk_grid::ChunkGrid;
use super::ground_vertices::GroundVertices;
use super::terrain_vertex::TerrainVertex;
use crate::render_error::RenderError;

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
    let side = grid.quads_per_side();
    let row = grid.vertices_per_side();
    let ground = GroundVertices::new(world, grid, palette);
    let mut mesh = Self {
      vertices: Vec::new(),
      lowest_meters: f32::INFINITY,
      highest_meters: f32::NEG_INFINITY,
      detail_errors_meters: [0.0; COARSER_LEVELS],
    };

    for j in 0..row {
      for i in 0..row {
        let vertex = ground.at(
          f64::from(chunk.cx * side + i),
          f64::from(chunk.cy * side + j),
          [i, j],
        )?;
        let height = vertex.position[1];

        mesh.lowest_meters = mesh.lowest_meters.min(height);
        mesh.highest_meters = mesh.highest_meters.max(height);
        mesh.vertices.push(vertex);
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
