//! The ground of the whole map at the coarsest level, drawn beyond the whole chunks.

use rules::GroundPalette;
use world::World;

use super::chunk_coord::ChunkCoord;
use super::chunk_grid::ChunkGrid;
use super::detail_error::detail_error;
use super::detail_index::{DETAIL_STRIDES, has_detail_level};
use super::ground_vertices::GroundVertices;
use super::terrain_vertex::TerrainVertex;
use crate::narrow::narrow;
use crate::render_error::RenderError;

/// Corners a quad's two triangles name, as `chunk_index` writes them.
const CORNERS_PER_QUAD: usize = 6;

/// The sides of a chunk's rim: north, east, south and west.
const RIM_SIDES: u32 = 4;

/// The whole map's ground at the coarsest level a chunk has, every chunk's part of it ready to
/// upload as one buffer. Plain data, built without a GPU.
///
/// Each chunk's part is a grid whose corners are [`HorizonMesh::stride`] vertices of the
/// world apart, the coarsest of `DETAIL_STRIDES` the chunk size has, and each corner is the
/// very vertex a whole chunk has there, height, normal and colour. Round its rim hangs a
/// skirt, a strip of the rim's own vertices let down by how far this level strays from the
/// finest (`detail_error`): where a whole chunk, whose rim keeps every vertex, meets a part
/// of the horizon along a line through fewer, the gap between the two lines is never more
/// than that, and the skirt fills it.
#[derive(Debug, Clone, PartialEq)]
pub struct HorizonMesh {
  /// Every chunk's vertices, chunk after chunk in `ChunkGrid::index_of` order and
  /// [`HorizonMesh::per_chunk`] to a chunk: the grid row by row from its north-west corner,
  /// then the skirt. Positions are in meters from the chunk's north-west corner.
  pub vertices: Vec<TerrainVertex>,
  /// How many vertices each chunk has.
  pub per_chunk: u32,
  /// How many vertices of the world apart the grid's corners are.
  pub stride: u32,
  /// Each chunk's lowest and highest vertex, in meters above sea level, skirt included.
  pub spans_meters: Vec<(f32, f32)>,
}

impl HorizonMesh {
  /// The coarsest level a chunk of `grid` has, as how many vertices apart its corners are:
  /// the last of `DETAIL_STRIDES` that fits, or `None` when none does.
  #[must_use]
  pub fn stride_of(grid: &ChunkGrid) -> Option<u32> {
    DETAIL_STRIDES
      .into_iter()
      .take_while(|stride| has_detail_level(grid, *stride))
      .last()
  }

  /// Cells along a side of one chunk's grid at `stride`.
  fn cells(grid: &ChunkGrid, stride: u32) -> u32 {
    grid.quads_per_side() / stride
  }

  /// The grid corners round a chunk's rim at `stride`, as (east, south) cells from its
  /// north-west corner, in order: the north side eastward, the east side southward, the
  /// south side westward and the west side northward, each side leaving its last corner to
  /// the next. That is the way round whose skirts face out of the chunk.
  fn rim(cells: u32) -> Vec<(u32, u32)> {
    let mut rim = Vec::new();

    for step in 0..cells {
      rim.push((step, 0));
    }

    for step in 0..cells {
      rim.push((cells, step));
    }

    for step in 0..cells {
      rim.push((cells - step, cells));
    }

    for step in 0..cells {
      rim.push((0, cells - step));
    }

    rim
  }

  /// Builds the horizon of `world`, cut as `grid` says and coloured by `palette`.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] when the chunk size has no coarser level,
  /// [`RenderError::OutsideWorld`] or [`RenderError::Rules`] as `ChunkMesh::build`.
  pub fn build(
    world: &World,
    grid: &ChunkGrid,
    palette: &GroundPalette,
  ) -> Result<Self, RenderError> {
    let mut mesh = Self::empty(grid)?;

    for chunk in grid.chunks() {
      mesh.add_chunk(world, grid, palette, chunk)?;
    }

    Ok(mesh)
  }

  /// A horizon for `grid` with no chunk in it yet.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] when the chunk size has no coarser level.
  pub fn empty(grid: &ChunkGrid) -> Result<Self, RenderError> {
    let stride = Self::stride_of(grid).ok_or_else(|| RenderError::UnsupportedWorld {
      what: "a chunk's coarsest level",
      found: format!("{} quads a side", grid.quads_per_side()),
      expected: "a side one of the detail strides divides into three cells or more",
    })?;
    let cells = Self::cells(grid, stride);

    Ok(Self {
      vertices: Vec::new(),
      per_chunk: (cells + 1) * (cells + 1) + RIM_SIDES * cells,
      stride,
      spans_meters: Vec::new(),
    })
  }

  /// Adds the next chunk's part, `chunk`, which must be the chunk after the last added in
  /// `ChunkGrid::index_of` order.
  ///
  /// # Errors
  ///
  /// As [`HorizonMesh::build`].
  pub fn add_chunk(
    &mut self,
    world: &World,
    grid: &ChunkGrid,
    palette: &GroundPalette,
    chunk: ChunkCoord,
  ) -> Result<(), RenderError> {
    let ground = GroundVertices::new(world, grid, palette);
    let stride = self.stride;
    let cells = Self::cells(grid, stride);
    let side = grid.quads_per_side();
    let (west, north) = (chunk.cx * side, chunk.cy * side);
    let row = grid.vertices_per_side();
    let mut heights = Vec::with_capacity((row * row) as usize);

    for j in 0..row {
      for i in 0..row {
        heights.push(narrow(
          ground.height_meters(f64::from(west + i), f64::from(north + j))?,
        ));
      }
    }

    let drop = detail_error(&heights, row as usize, stride as usize);
    let first = self.vertices.len();
    let (mut lowest, mut highest) = (f32::INFINITY, f32::NEG_INFINITY);

    for j in 0..=cells {
      for i in 0..=cells {
        let (east, south) = (i * stride, j * stride);
        let vertex = ground.at(
          f64::from(west + east),
          f64::from(north + south),
          [east, south],
        )?;

        lowest = lowest.min(vertex.position[1]);
        highest = highest.max(vertex.position[1]);
        self.vertices.push(vertex);
      }
    }

    for (east, south) in Self::rim(cells) {
      let corner = first + (south * (cells + 1) + east) as usize;

      if let Some(mut hung) = self.vertices.get(corner).copied() {
        hung.position[1] -= drop;
        lowest = lowest.min(hung.position[1]);
        self.vertices.push(hung);
      }
    }

    self.spans_meters.push((lowest, highest));

    Ok(())
  }

  /// The triangle list every chunk's part of the horizon shares, wound as `chunk_index`
  /// winds the ground: the grid, each cell cut as a quad of the finest level is, then the
  /// skirt, each strip facing out of the chunk.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] when the chunk size has no coarser level, or a
  /// vertex number does not fit 16 bits.
  pub fn index(grid: &ChunkGrid) -> Result<Vec<u16>, RenderError> {
    let mesh = Self::empty(grid)?;
    let cells = Self::cells(grid, mesh.stride);
    let row = cells + 1;
    let skirt = row * row;
    let rim = Self::rim(cells);
    let mut corners: Vec<u32> = Vec::with_capacity(
      (cells * cells) as usize * CORNERS_PER_QUAD + rim.len() * CORNERS_PER_QUAD,
    );

    for j in 0..cells {
      for i in 0..cells {
        let a = j * row + i;
        let b = a + row;

        corners.extend([a, b, a + 1, a + 1, b, b + 1]);
      }
    }

    // `rim` has 4 * cells corners, far below what `u32` counts.
    let around = u32::try_from(rim.len()).unwrap_or(u32::MAX);

    for (at, (east, south)) in (0..around).zip(&rim) {
      let next = (at + 1) % around;
      let (next_east, next_south) = rim.get(next as usize).copied().unwrap_or((0, 0));
      let (p, q) = (south * row + east, next_south * row + next_east);
      let (p_hung, q_hung) = (skirt + at, skirt + next);

      corners.extend([p, q, p_hung, q, q_hung, p_hung]);
    }

    corners
      .into_iter()
      .map(|corner| {
        u16::try_from(corner).map_err(|_| RenderError::UnsupportedWorld {
          what: "a horizon chunk's vertex number",
          found: corner.to_string(),
          expected: "at most 65535",
        })
      })
      .collect()
  }
}
