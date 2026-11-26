//! The triangle lists far chunks are drawn with: fewer triangles over the same vertices.

use super::chunk_grid::ChunkGrid;
use crate::render_error::RenderError;

/// How many vertices apart the corners of a coarser level's triangles are, for each level
/// after the finest. Each is twice the last, so a level has a quarter of the triangles of
/// the one before; a chunk whose side they do not all divide, or that would be left with
/// fewer than [`FEWEST_CELLS`] cells a side, has only the levels that fit.
pub const DETAIL_STRIDES: [u32; 3] = [2, 4, 8];

/// How many levels of detail a chunk has after its finest.
pub const COARSER_LEVELS: usize = DETAIL_STRIDES.len();

/// The fewest coarse cells a side a level may have: a rim cell on each side and one inside.
const FEWEST_CELLS: u32 = 3;

/// Whether a chunk of `grid` can be drawn with corners `stride` vertices apart.
#[must_use]
pub fn has_detail_level(grid: &ChunkGrid, stride: u32) -> bool {
  let side = grid.quads_per_side();

  stride > 1 && side.is_multiple_of(stride) && side / stride >= FEWEST_CELLS
}

/// Builds the triangle list that draws one chunk of `grid` with corners `stride` vertices
/// apart, over the same vertices as [`super::chunk_index::chunk_index`] and wound the same
/// way.
///
/// Inside, each cell of `stride` by `stride` quads is two triangles, cut as the finest
/// level cuts a quad. The cells along the chunk's rim are fans that still take in every
/// vertex of the rim. A chunk's rim is therefore the same line at every level: whatever
/// levels two neighbours are drawn with, they meet along the very same vertices, with no
/// gap to close and no skirt to hide one.
///
/// # Errors
///
/// [`RenderError::UnsupportedWorld`] if `grid` has no such level ([`has_detail_level`]) or a
/// vertex number does not fit 16 bits.
pub fn detail_index(grid: &ChunkGrid, stride: u32) -> Result<Vec<u16>, RenderError> {
  if !has_detail_level(grid, stride) {
    return Err(RenderError::UnsupportedWorld {
      what: "a chunk's detail level",
      found: format!("{} quads a side cut every {stride}", grid.quads_per_side()),
      expected: "a side the stride divides into three cells or more",
    });
  }

  let side = grid.quads_per_side();
  let row = grid.vertices_per_side();
  let mut corners: Vec<(u32, u32)> = Vec::new();

  for top in (0..side).step_by(stride as usize) {
    for left in (0..side).step_by(stride as usize) {
      let (right, bottom) = (left + stride, top + stride);
      // Which of the cell's sides lie on the chunk's rim, and so keep every vertex.
      let rim = [top == 0, right == side, bottom == side, left == 0];
      let step = |on_rim: bool| if on_rim { 1 } else { stride };
      // The cell's outline: north side eastward, east side southward, south side westward,
      // west side northward. Each side leaves its last corner to the next.
      let mut outline: Vec<(u32, u32)> = Vec::new();

      outline.extend(
        (left..right)
          .step_by(step(rim[0]) as usize)
          .map(|x| (x, top)),
      );
      outline.extend(
        (top..bottom)
          .step_by(step(rim[1]) as usize)
          .map(|y| (right, y)),
      );
      outline.extend(
        (left + 1..=right)
          .rev()
          .step_by(step(rim[2]) as usize)
          .map(|x| (x, bottom)),
      );
      outline.extend(
        (top + 1..=bottom)
          .rev()
          .step_by(step(rim[3]) as usize)
          .map(|y| (left, y)),
      );

      // The fan's hub: a corner neither of whose sides is on the rim, so that no triangle
      // of the fan has all three corners on one line. An inside cell's is its north-east
      // corner, which cuts it as the finest level cuts a quad. Every cell has one, since a
      // side has three cells or more.
      let hubs = [
        ((left, top), rim[3] || rim[0]),
        ((right, top), rim[0] || rim[1]),
        ((right, bottom), rim[1] || rim[2]),
        ((left, bottom), rim[2] || rim[3]),
      ];
      let inside = !rim.contains(&true);
      let hub = if inside {
        (right, top)
      } else {
        hubs
          .iter()
          .find(|(_corner, on_rim)| !on_rim)
          .map_or((left, top), |(corner, _on_rim)| *corner)
      };
      let start = outline.iter().position(|at| *at == hub).unwrap_or(0);

      outline.rotate_left(start);

      for pair in outline.get(1..).unwrap_or(&[]).windows(2) {
        if let [first, second] = pair {
          // The outline runs clockwise seen from above; the triangles are wound the other
          // way, as the finest level's are.
          corners.extend([hub, *second, *first]);
        }
      }
    }
  }

  corners
    .into_iter()
    .map(|(x, y)| {
      let vertex = y * row + x;

      u16::try_from(vertex).map_err(|_| RenderError::UnsupportedWorld {
        what: "a chunk's vertex number",
        found: vertex.to_string(),
        expected: "at most 65535",
      })
    })
    .collect()
}
