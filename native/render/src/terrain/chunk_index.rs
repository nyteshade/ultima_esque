//! The triangle list every terrain chunk shares. Mirrors `buildChunkIndex` in
//! `renderer/terrain/chunk-geometry.js`.

use super::chunk_grid::ChunkGrid;
use crate::render_error::RenderError;

/// Builds the triangle index list for one chunk of `grid`: two triangles per quad, six indices
/// per quad, row by row from the north-west corner. Every chunk has the same layout, so one
/// list serves them all. Each triangle is counter-clockwise seen from above.
///
/// # Errors
///
/// [`RenderError::UnsupportedWorld`] if a vertex number does not fit 16 bits, which a
/// [`ChunkGrid`] already rules out.
pub fn chunk_index(grid: &ChunkGrid) -> Result<Vec<u16>, RenderError> {
  let side = grid.quads_per_side();
  let row = grid.vertices_per_side();
  let mut index = Vec::new();

  for j in 0..side {
    for i in 0..side {
      let a = j * row + i;
      let b = a + row;

      for vertex in [a, b, a + 1, a + 1, b, b + 1] {
        index.push(
          u16::try_from(vertex).map_err(|_| RenderError::UnsupportedWorld {
            what: "a chunk's vertex number",
            found: vertex.to_string(),
            expected: "at most 65535",
          })?,
        );
      }
    }
  }

  Ok(index)
}
