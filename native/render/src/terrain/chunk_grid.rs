//! How a world is cut into terrain chunks, and which of them are in view.
//!
//! Mirrors the chunk loop of `createChunks` in `renderer/chunks.js`.

use world::Manifest;
use world::js_number::max;
use world::wrap::nearest_wrapped_delta;

use super::chunk_coord::ChunkCoord;
use super::chunk_placement::ChunkPlacement;
use crate::render_error::RenderError;

/// A chunk's centre is this fraction of a chunk from its corner, and a nearest copy is never
/// further than the map divided by this. Mirrors `chunkTiles / 2` in chunks.js.
const HALVES: f64 = 2.0;

/// The most vertices one chunk may hold: its triangles name vertices with 16-bit numbers, as
/// the `Uint16Array` index in chunk-geometry.js does.
const MOST_CHUNK_VERTICES: u64 = 1 << 16;

/// The sizes that decide how a world's ground is cut into chunks. Made only from a manifest
/// that this renderer can draw, so everything built from it can rely on those sizes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChunkGrid {
  /// Side of one chunk, in tiles.
  chunk_tiles: u32,
  /// Chunks across the map, west to east.
  chunks_wide: u32,
  /// Chunks down the map, north to south.
  chunks_high: u32,
  /// Chunks in the whole map.
  chunk_count: u32,
  /// Quads along one side of a chunk.
  quads_per_side: u32,
  /// Map width, in tiles.
  width_tiles: u32,
  /// Map height, in tiles.
  height_tiles: u32,
  /// Grid vertices along one side of a tile.
  vertices_per_tile: u32,
  /// Side of the world's vertex grid, in vertices.
  vertex_width: u32,
  /// Side of one tile, in meters.
  tile_meters: f64,
}

impl ChunkGrid {
  /// Reads the chunk sizes of a world.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] when the world does not wrap on both axes, its vertex
  /// grid is not square or not `widthTiles * verticesPerTile` wide, a size is zero, the map is
  /// not a whole number of chunks, or a chunk holds more vertices than 16-bit indices reach.
  pub fn new(manifest: &Manifest) -> Result<Self, RenderError> {
    let chunks_wide = manifest
      .width_tiles
      .checked_div(manifest.chunk_tiles)
      .unwrap_or(0);
    let chunks_high = manifest
      .height_tiles
      .checked_div(manifest.chunk_tiles)
      .unwrap_or(0);
    let grid = Self {
      chunk_tiles: manifest.chunk_tiles,
      chunks_wide,
      chunks_high,
      // Zero stands for "too many to count" as well as "none"; both are refused below.
      chunk_count: chunks_wide.checked_mul(chunks_high).unwrap_or(0),
      quads_per_side: manifest
        .chunk_tiles
        .checked_mul(manifest.vertices_per_tile)
        .unwrap_or(0),
      width_tiles: manifest.width_tiles,
      height_tiles: manifest.height_tiles,
      vertices_per_tile: manifest.vertices_per_tile,
      vertex_width: manifest.vertex_width,
      tile_meters: manifest.tile_size_meters,
    };
    let refuse = |what, found: String, expected| RenderError::UnsupportedWorld {
      what,
      found,
      expected,
    };
    let side = u64::from(grid.quads_per_side);
    let whole_chunks = u64::from(grid.chunks_wide) * u64::from(grid.chunk_tiles)
      == u64::from(grid.width_tiles)
      && u64::from(grid.chunks_high) * u64::from(grid.chunk_tiles) == u64::from(grid.height_tiles);

    if !(manifest.wrap.x && manifest.wrap.y) {
      return Err(refuse(
        "wrap",
        format!("x {} y {}", manifest.wrap.x, manifest.wrap.y),
        "a map that repeats on both axes",
      ));
    }

    if side == 0 || grid.chunk_count == 0 || !whole_chunks {
      return Err(refuse(
        "chunkTiles",
        format!(
          "{} with {} vertices per tile on a {}x{} tile map",
          grid.chunk_tiles, grid.vertices_per_tile, grid.width_tiles, grid.height_tiles
        ),
        "a map that is a whole number of chunks, at least one, each at least one quad wide",
      ));
    }

    if (side + 1) * (side + 1) > MOST_CHUNK_VERTICES {
      return Err(refuse(
        "vertices along a chunk's side",
        (side + 1).to_string(),
        "at most 256, so a chunk's vertices can be named with 16-bit numbers",
      ));
    }

    if manifest.vertex_width != manifest.vertex_height
      || u64::from(manifest.vertex_width)
        != u64::from(manifest.width_tiles) * u64::from(manifest.vertices_per_tile)
    {
      return Err(refuse(
        "vertex grid",
        format!("{}x{}", manifest.vertex_width, manifest.vertex_height),
        "a square grid, widthTiles * verticesPerTile on each side",
      ));
    }

    if !(grid.tile_meters.is_finite() && grid.tile_meters > 0.0) {
      return Err(refuse(
        "tileSizeMeters",
        grid.tile_meters.to_string(),
        "a length above zero",
      ));
    }

    Ok(grid)
  }

  /// Side of one tile, in meters.
  #[must_use]
  pub fn tile_meters(&self) -> f64 {
    self.tile_meters
  }

  /// Side of one chunk, in tiles.
  #[must_use]
  pub fn chunk_tiles(&self) -> u32 {
    self.chunk_tiles
  }

  /// Map width and height, in tiles.
  #[must_use]
  pub fn map_tiles(&self) -> (u32, u32) {
    (self.width_tiles, self.height_tiles)
  }

  /// Grid vertices along one side of a tile.
  #[must_use]
  pub fn vertices_per_tile(&self) -> u32 {
    self.vertices_per_tile
  }

  /// Side of the world's vertex grid, in vertices.
  #[must_use]
  pub fn vertex_width(&self) -> u32 {
    self.vertex_width
  }

  /// Quads along one side of a chunk: `chunkTiles * verticesPerTile`, at most 255.
  #[must_use]
  pub fn quads_per_side(&self) -> u32 {
    self.quads_per_side
  }

  /// Vertices along one side of a chunk: one more than its quads, so that neighbouring chunks
  /// each hold the row they share and the seam between them is closed.
  #[must_use]
  pub fn vertices_per_side(&self) -> u32 {
    self.quads_per_side + 1
  }

  /// How many chunks the map has.
  #[must_use]
  pub fn chunk_count(&self) -> u32 {
    self.chunk_count
  }

  /// Every chunk of the map, row by row from the north-west corner: the order of
  /// [`ChunkGrid::index_of`].
  pub fn chunks(&self) -> impl Iterator<Item = ChunkCoord> + use<> {
    let wide = self.chunks_wide;

    (0..self.chunks_high).flat_map(move |cy| (0..wide).map(move |cx| ChunkCoord { cx, cy }))
  }

  /// Position of a chunk in row-major order, or `None` for a chunk the map does not have.
  #[must_use]
  pub fn index_of(&self, chunk: ChunkCoord) -> Option<usize> {
    if chunk.cx >= self.chunks_wide || chunk.cy >= self.chunks_high {
      return None;
    }

    usize::try_from(chunk.cy * self.chunks_wide + chunk.cx).ok()
  }

  /// The chunk at a position in row-major order, or `None` past the last chunk. The inverse
  /// of [`ChunkGrid::index_of`].
  #[must_use]
  pub fn chunk_at(&self, position: usize) -> Option<ChunkCoord> {
    let position = u32::try_from(position)
      .ok()
      .filter(|position| *position < self.chunk_count)?;

    Some(ChunkCoord {
      cx: position % self.chunks_wide,
      cy: position / self.chunks_wide,
    })
  }

  /// The furthest the ground is drawn from the camera, in tiles: half the map less one chunk.
  ///
  /// Each chunk is drawn once, at its copy nearest the camera, which is only right while
  /// nothing in view is further than half the map away (see `nearest_wrapped_delta`). A chunk
  /// whose near edge is in view reaches one chunk further, hence the chunk taken off. Never
  /// below zero: on a map too small for that, only the chunk under the camera is drawn.
  #[must_use]
  pub fn view_tiles(&self) -> f64 {
    let narrowest = f64::from(self.width_tiles.min(self.height_tiles));

    (narrowest / HALVES - f64::from(self.chunk_tiles)).max(0.0)
  }

  /// The most chunks that can be within `view_tiles` of any one point: the most
  /// [`ChunkGrid::placements`] ever returns for that view.
  ///
  /// A chunk is in view when its centre is less than `view_tiles` and half a chunk from the
  /// point on both axes, a window `2 * view_tiles + chunk_tiles` wide. Centres are a chunk
  /// apart, so the window holds at most its width in chunks, rounded up, on each axis, and no
  /// more than the map has. The count is the product of the two axes.
  #[must_use]
  pub fn most_in_view(&self, view_tiles: f64) -> usize {
    let chunk_tiles = f64::from(self.chunk_tiles);
    let window = ((HALVES * view_tiles + chunk_tiles) / chunk_tiles).ceil();
    let on_axis = |chunks: u32| {
      // A view that is not a number, or below zero, sees nothing; the cast saturates for
      // one too wide to count, which the map's own size then caps.
      #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number of chunks, zero or more; saturating is right for a huge view"
      )]
      let in_window = if window > 0.0 { window as usize } else { 0 };

      in_window.min(chunks as usize)
    };

    on_axis(self.chunks_wide) * on_axis(self.chunks_high)
  }

  /// How many built chunks are kept before the furthest are let go: as many as one view can
  /// need at once ([`ChunkGrid::most_in_view`] of [`ChunkGrid::view_tiles`]).
  ///
  /// Nothing in view is ever let go, because a view never needs more than this; and a chunk
  /// that has gone out of view is kept for as long as the view in use needs fewer, which
  /// spares rebuilding it if the camera turns back.
  #[must_use]
  pub fn chunk_budget(&self) -> usize {
    self.most_in_view(self.view_tiles())
  }

  /// Where a chunk's nearest copy is relative to a point, in tiles: the placement
  /// [`ChunkGrid::placements`] gives it when it is in view. `focus_x` and `focus_y` are in
  /// tiles and wrap.
  #[must_use]
  pub fn placement_of(&self, chunk: ChunkCoord, focus_x: f64, focus_y: f64) -> ChunkPlacement {
    let chunk_tiles = f64::from(self.chunk_tiles);
    let half = chunk_tiles / HALVES;
    let dx = nearest_wrapped_delta(
      f64::from(chunk.cx) * chunk_tiles + half,
      focus_x,
      f64::from(self.width_tiles),
    );
    let dy = nearest_wrapped_delta(
      f64::from(chunk.cy) * chunk_tiles + half,
      focus_y,
      f64::from(self.height_tiles),
    );

    ChunkPlacement {
      chunk,
      east_tiles: dx - half,
      south_tiles: dy - half,
      // JavaScript's Math.max, which keeps a NaN where `f64::max` would drop it: a focus
      // that is not a number is then within reach of nothing.
      reach_tiles: max(dx.abs(), dy.abs()) - half,
    }
  }

  /// The chunks within `view_tiles` of a point, each at its copy nearest that point, nearest
  /// first. `focus_x` and `focus_y` are in tiles and may be any finite number: the map wraps.
  /// A focus that is not finite sees no chunks.
  #[must_use]
  pub fn placements(&self, focus_x: f64, focus_y: f64, view_tiles: f64) -> Vec<ChunkPlacement> {
    let mut placements: Vec<ChunkPlacement> = self
      .chunks()
      .map(|chunk| self.placement_of(chunk, focus_x, focus_y))
      .filter(|placement| placement.reach_tiles < view_tiles)
      .collect();

    placements.sort_by(|a, b| a.reach_tiles.total_cmp(&b.reach_tiles));

    placements
  }
}
