//! How far a coarser level of a chunk strays from its finest.

/// The furthest, in meters, that a chunk drawn with corners `stride` vertices apart is from
/// the same chunk at its finest, measured up and down at every vertex the coarser level
/// leaves out: the height there against the height of the coarse triangle over it.
///
/// `heights` are the chunk's vertex heights row by row, `per_side` to a row. Each cell of
/// `stride` by `stride` quads is taken as the two triangles the inside of a level is made
/// of; the cells of the rim are fans through more of the true vertices, and are held to the
/// same measure. Zero when the chunk has no such level.
#[must_use]
pub fn detail_error(heights: &[f32], per_side: usize, stride: usize) -> f32 {
  let side = per_side.saturating_sub(1);

  if stride < 2 || side == 0 || !side.is_multiple_of(stride) || heights.len() < per_side * per_side
  {
    return 0.0;
  }

  let height = |x: usize, y: usize| heights.get(y * per_side + x).copied().unwrap_or(0.0);
  // Vertex counts within a chunk are far below what `f32` holds exactly.
  #[expect(
    clippy::cast_precision_loss,
    reason = "a chunk has at most 255 quads a side"
  )]
  let share = |steps: usize| steps as f32 / stride as f32;
  let mut furthest = 0.0_f32;

  for top in (0..side).step_by(stride) {
    for left in (0..side).step_by(stride) {
      let (right, bottom) = (left + stride, top + stride);
      let (north_west, north_east) = (height(left, top), height(right, top));
      let (south_west, south_east) = (height(left, bottom), height(right, bottom));

      for v in 0..=stride {
        for u in 0..=stride {
          // The cell is cut from its north-east corner to its south-west.
          let coarse = if u + v <= stride {
            north_west + (north_east - north_west) * share(u) + (south_west - north_west) * share(v)
          } else {
            south_east
              + (south_west - south_east) * share(stride - u)
              + (north_east - south_east) * share(stride - v)
          };

          furthest = furthest.max((height(left + u, top + v) - coarse).abs());
        }
      }
    }
  }

  furthest
}
