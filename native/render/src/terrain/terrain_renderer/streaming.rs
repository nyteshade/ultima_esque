//! Taking in built chunks, ordering more and letting go of the furthest.

use super::pipelines::ChunkOffset;
use super::placed_chunk::PlacedChunk;
use super::terrain_renderer::{BuiltChunk, ChunkBuffers, TerrainRenderer};
use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::narrow::narrow;
use crate::render_error::RenderError;
use crate::scene::{GroundReadiness, SceneReport};
use crate::shadow::GroundSpan;
use crate::terrain::chunk_cache::ChunkCache;
use crate::terrain::chunk_coord::ChunkCoord;
use wgpu::util::DeviceExt;

impl TerrainRenderer {
  /// Uploads one finished chunk's mesh and keeps it, or passes on why it could not be
  /// built, and sets what stands on it aside for [`TerrainRenderer::take_things`].
  fn keep(
    &mut self,
    gpu: &Gpu,
    (chunk, (mesh, things)): (ChunkCoord, BuiltChunk),
  ) -> Result<(), RenderError> {
    let mesh = mesh?;

    if let Some(position) = self.grid.index_of(chunk) {
      self.fresh_things.push((position, things?));
      self.chunks.keep(
        position,
        ChunkBuffers {
          vertices: gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
              label: Some("terrain chunk vertices"),
              contents: bytemuck::cast_slice(&mesh.vertices),
              usage: wgpu::BufferUsages::VERTEX,
            }),
          lowest_meters: f64::from(mesh.lowest_meters),
          highest_meters: f64::from(mesh.highest_meters),
          detail_errors_meters: mesh
            .detail_errors_meters
            .iter()
            .take(self.coarser.len())
            .map(|error| f64::from(*error))
            .collect(),
        },
      );
    }

    Ok(())
  }

  /// Takes in the meshes the builder has finished, orders the chunks that have come within
  /// the whole chunks' reach, lets go of built chunks beyond the budget, and places every
  /// built chunk within that reach at its copy nearest `camera`, and every other chunk the
  /// haze leaves in sight on the horizon. The haze is complete `haze_far_meters` from the
  /// eye (`rules::fog::Fog::far_meters`), and no ground is placed beyond it. With
  /// [`GroundReadiness::WholeView`] it waits until every chunk within the whole chunks'
  /// reach is built.
  ///
  /// Returns what it did (the chunks drawn and the triangles are filled in by
  /// [`TerrainRenderer::choose`]) and how low and how high the placed whole chunks reach.
  ///
  /// # Errors
  ///
  /// [`RenderError::OutsideWorld`] or [`RenderError::Rules`] when the world's grids do not
  /// hold what its manifest says, or [`RenderError::ChunkBuilderStopped`].
  pub(crate) fn take_in(
    &mut self,
    gpu: &Gpu,
    camera: &Camera,
    haze_far_meters: f64,
    readiness: GroundReadiness,
  ) -> Result<(SceneReport, GroundSpan), RenderError> {
    let tile = self.grid.tile_meters();
    let (focus_x, focus_y) = (camera.east_meters / tile, camera.south_meters / tile);
    let (whole_meters, horizon_meters) = self.reach.this_frame(haze_far_meters);
    let whole_tiles = whole_meters / tile;
    let placements = self
      .grid
      .placements(focus_x, focus_y, horizon_meters / tile);
    let (whole_placements, far_placements): (Vec<_>, Vec<_>) = placements
      .into_iter()
      .partition(|placement| placement.reach_tiles < whole_tiles);
    let placements = whole_placements;
    // `ChunkGrid` is a handful of numbers, copied so the closures below borrow nothing of
    // `self`.
    let grid = self.grid;
    let position_of = move |chunk| grid.index_of(chunk);
    let mut in_view = vec![false; self.grid.chunk_count() as usize];
    let mut chunks_built = 0;

    self.whole_meters = whole_meters;

    for placement in &placements {
      if let Some(seen) = position_of(placement.chunk).and_then(|at| in_view.get_mut(at)) {
        *seen = true;
      }
    }

    for (chunk, mesh) in self.builder.collect() {
      self.uploads.push(chunk, mesh);
    }

    // A few a frame, so that a row of chunks finished together does not make one frame
    // long; all of them when the frame waits for its whole view.
    for built in self.uploads.take(readiness == GroundReadiness::WholeView) {
      self.keep(gpu, built)?;
      chunks_built += 1;
    }

    let missing = |chunks: &ChunkCache<ChunkBuffers>| {
      placements
        .iter()
        .map(|placement| placement.chunk)
        .filter(|chunk| position_of(*chunk).is_some_and(|at| chunks.get(at).is_none()))
        .collect::<Vec<_>>()
    };
    // What is built and waiting its turn to be uploaded is not ordered again.
    let unbuilt: Vec<ChunkCoord> = missing(&self.chunks)
      .into_iter()
      .filter(|chunk| !self.uploads.holds(chunk))
      .collect();

    // Nearest first, as the placements are.
    self.builder.order(unbuilt);

    if readiness == GroundReadiness::WholeView {
      while !missing(&self.chunks).is_empty() {
        let Some(built) = self.builder.wait()? else {
          break;
        };

        self.keep(gpu, built)?;
        chunks_built += 1;
      }
    }

    let chunks_let_go = self.chunks.let_go(
      |position| in_view.get(position).copied().unwrap_or(false),
      |position| {
        grid.chunk_at(position).map_or(f64::INFINITY, |chunk| {
          grid.placement_of(chunk, focus_x, focus_y).reach_tiles
        })
      },
    );
    let mut offsets: Vec<ChunkOffset> = Vec::new();
    let mut span = GroundSpan::EMPTY;
    let mut chunks_waiting = 0;
    // Whole chunks still being built are drawn from the horizon meanwhile.
    let mut on_horizon = Vec::new();

    self.placed.clear();
    self.horizon_placed.clear();

    for placement in placements {
      let Some(position) = self.grid.index_of(placement.chunk) else {
        continue;
      };
      let Some(buffers) = self.chunks.get(position) else {
        chunks_waiting += 1;
        on_horizon.push(placement);

        continue;
      };
      let (east, south) = (placement.east_tiles * tile, placement.south_tiles * tile);

      offsets.push([narrow(east), 0.0, narrow(south)]);
      span = span.with(buffers.lowest_meters, buffers.highest_meters);
      self.placed.push(PlacedChunk {
        position,
        east_meters: east,
        south_meters: south,
        lowest_meters: buffers.lowest_meters,
        highest_meters: buffers.highest_meters,
      });
    }

    on_horizon.extend(far_placements);

    for placement in on_horizon {
      let Some(position) = self.grid.index_of(placement.chunk) else {
        continue;
      };
      let (lowest, highest) = self
        .horizon
        .spans_meters
        .get(position)
        .copied()
        .unwrap_or((0.0, 0.0));
      let (east, south) = (placement.east_tiles * tile, placement.south_tiles * tile);

      offsets.push([narrow(east), 0.0, narrow(south)]);
      self.horizon_placed.push(PlacedChunk {
        position,
        east_meters: east,
        south_meters: south,
        lowest_meters: lowest,
        highest_meters: highest,
      });
    }

    // `offsets` holds at most one entry per chunk, which is what the buffer was sized for:
    // a chunk is placed whole or on the horizon, never both.
    if !offsets.is_empty() {
      gpu
        .queue
        .write_buffer(&self.offsets, 0, bytemuck::cast_slice(&offsets));
    }

    Ok((
      SceneReport {
        chunks_built,
        chunks_waiting,
        chunks_let_go: u32::try_from(chunks_let_go).unwrap_or(u32::MAX),
        chunks_held: u32::try_from(self.chunks.held()).unwrap_or(u32::MAX),
        ground_bytes: self.gpu_bytes(),
        ..SceneReport::default()
      },
      span,
    ))
  }
}
