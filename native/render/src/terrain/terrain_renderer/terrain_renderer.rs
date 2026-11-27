//! The terrain chunks on the GPU: built as they come into view, drawn where they are nearest.

use std::sync::Arc;

use rules::GroundPalette;
use wgpu::util::DeviceExt;
use world::World;

use super::horizon::Horizon;
use super::pipelines::{ChunkOffset, picture_pipeline, shadow_pipeline};
use super::placed_chunk::PlacedChunk;
use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::scene::FrameUniform;
use crate::shadow::{CASCADE_COUNT, ShadowMaps};
use crate::terrain::chunk_builder::{BuiltMesh, ChunkBuilder};
use crate::terrain::chunk_cache::ChunkCache;
use crate::terrain::chunk_coord::ChunkCoord;
use crate::terrain::chunk_grid::ChunkGrid;
use crate::terrain::chunk_index::chunk_index;
use crate::terrain::chunk_mesh::ChunkMesh;
use crate::terrain::detail_index::{DETAIL_STRIDES, detail_index, has_detail_level};
use crate::terrain::grain::GrainGroup;
use crate::terrain::ground_reach::GroundReach;
use crate::terrain::upload_queue::UploadQueue;
use crate::things::{ChunkThings, ThingSource};
use crate::water::{SeaFigures, SeaGroup};

/// Indices that draw one quad: two triangles of three corners each, as `chunk_index` writes.
const INDICES_PER_QUAD: u32 = 6;

/// One chunk's mesh on the GPU.
pub(super) struct ChunkBuffers {
  /// The chunk's vertices.
  pub(super) vertices: wgpu::Buffer,
  /// Height of the chunk's lowest vertex, in meters above sea level.
  pub(super) lowest_meters: f64,
  /// Height of the chunk's highest vertex, in meters above sea level.
  pub(super) highest_meters: f64,
  /// How far each coarser level strays from the finest, in meters, for the levels the
  /// renderer has (`TerrainRenderer::coarser`).
  pub(super) detail_errors_meters: Vec<f64>,
}

/// What the builder's threads make for one chunk: its ground, and what stands on it.
pub(super) type BuiltChunk = (BuiltMesh, Result<ChunkThings, RenderError>);

/// Every terrain chunk of one world, and the horizon beyond them.
///
/// The horizon, the whole map at the coarsest level, is built when the world is opened. No
/// whole chunk is built up front: a chunk's mesh is built on a worker thread when it first
/// comes within the whole chunks' reach (`GroundReach`), nearest first, and uploaded in the
/// frame after it is finished, so building never holds a frame up. Built chunks are kept up
/// to the reach's budget and the furthest out of view are then let go. Each frame the chunks
/// within that reach that are built are drawn at their copies nearest the camera, so the
/// map repeats without a seam: into the picture those the camera sees, and into each shadow
/// map those that can cast into it. Every other chunk within the frame's haze is drawn into
/// the picture from the horizon.
pub(crate) struct TerrainRenderer {
  /// How the world is cut into chunks.
  pub(super) grid: ChunkGrid,
  /// How far the ground is drawn, and how far of it from whole chunks.
  pub(super) reach: GroundReach,
  /// How far whole chunks are drawn this frame, in meters.
  pub(super) whole_meters: f64,
  /// The whole map's ground at the coarsest level.
  pub(super) horizon: Horizon,
  /// The chunks drawn from the horizon this frame, nearest first. Each one's place in the
  /// instance buffer of chunk offsets is its place here after the whole chunks of `placed`.
  pub(super) horizon_placed: Vec<PlacedChunk>,
  /// Places in the instance buffer of the chunks of `horizon_placed` the camera sees.
  pub(super) horizon_in_picture: Vec<u32>,
  /// Builds the meshes on other threads.
  pub(super) builder: ChunkBuilder<BuiltChunk>,
  /// The chunks the builder has finished that have not yet been uploaded.
  pub(super) uploads: UploadQueue<ChunkCoord, BuiltChunk>,
  /// What stands in the chunks uploaded since [`TerrainRenderer::take_things`] was last
  /// called, each with its chunk's position in the cache.
  pub(super) fresh_things: Vec<(usize, ChunkThings)>,
  /// The shader and fixed-function state the ground is drawn into the picture with.
  pub(super) pipeline: wgpu::RenderPipeline,
  /// The same for drawing it into a shadow map.
  pub(super) shadow_pipeline: wgpu::RenderPipeline,
  /// The rock's, the sand's and the soil's grain, which the picture's pipeline reads.
  pub(super) grain: GrainGroup,
  /// The triangle list all chunks share.
  pub(super) index: wgpu::Buffer,
  /// How many indices `index` holds.
  pub(super) index_count: u32,
  /// The triangle lists far chunks are drawn with, from the first coarser level on, each
  /// with how many indices it holds (`detail_index`). Only the levels the chunk size has.
  pub(super) coarser: Vec<(wgpu::Buffer, u32)>,
  /// The level each chunk was last drawn into the picture with, by its position in the
  /// chunk cache: 0 is the finest. What keeps a chunk from flickering between two levels.
  pub(super) level_of: Vec<u8>,
  /// The level each entry of `in_picture` is drawn with this frame.
  pub(super) in_picture_levels: Vec<u8>,
  /// This frame's [`ChunkOffset`]s, one per entry of `placed`. Holds as many as the map has
  /// chunks.
  pub(super) offsets: wgpu::Buffer,
  /// Each chunk's mesh once built and uploaded, by its position in `ChunkGrid::index_of`.
  pub(super) chunks: ChunkCache<ChunkBuffers>,
  /// The built chunks within the view distance this frame, nearest first.
  pub(super) placed: Vec<PlacedChunk>,
  /// Places in `placed` of the chunks the camera sees.
  pub(super) in_picture: Vec<u32>,
  /// For each shadow map, places in `placed` of the chunks that may cast into it.
  pub(super) casting: [Vec<u32>; CASCADE_COUNT],
}

impl TerrainRenderer {
  /// Builds the pipelines and the shared buffers for `world`, whose sea `figures`
  /// describes. No chunk is built yet. `things` says what stands in each chunk, and is
  /// asked on the builder's threads as each chunk's ground is built.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`], [`RenderError::Rules`] or [`RenderError::World`]
  /// when the world is not one this renderer draws,
  /// [`RenderError::ChunkBuilderStopped`] when the builder's threads cannot be started, or
  /// [`RenderError::TextureBytes`] if a grain's painting is not the size its texture is.
  pub(crate) fn new(
    gpu: &Gpu,
    world: Arc<World>,
    frame: &FrameUniform,
    shadows: &ShadowMaps,
    sea: &SeaGroup,
    figures: &SeaFigures,
    things: Option<Arc<dyn ThingSource>>,
  ) -> Result<Self, RenderError> {
    let grid = ChunkGrid::new(&world.manifest)?;
    let reach = GroundReach::of(&world.manifest, &grid);
    let horizon = Horizon::new(gpu, &world, &grid)?;
    let palette = GroundPalette::new(&world.manifest)?;
    let indices = chunk_index(&grid)?;
    let builder = {
      let world = Arc::clone(&world);

      ChunkBuilder::with(
        grid,
        ChunkBuilder::workers_for_this_machine(),
        move |chunk| {
          (
            ChunkMesh::build(&world, &grid, &palette, chunk),
            things
              .as_ref()
              .map_or_else(|| Ok(ChunkThings::default()), |source| source.chunk(chunk)),
          )
        },
      )?
    };
    let index = gpu
      .device
      .create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("terrain chunk index"),
        contents: bytemuck::cast_slice(&indices),
        usage: wgpu::BufferUsages::INDEX,
      });
    let offsets = gpu.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("terrain chunk offsets"),
      size: u64::from(grid.chunk_count()) * size_of::<ChunkOffset>() as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });

    let grain = GrainGroup::new(gpu)?;
    let mut coarser = Vec::new();

    // The levels are in order of coarseness, and a level that does not fit ends them.
    for stride in DETAIL_STRIDES
      .into_iter()
      .take_while(|stride| has_detail_level(&grid, *stride))
    {
      let list = detail_index(&grid, stride)?;

      coarser.push((
        gpu
          .device
          .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("terrain chunk index, coarser"),
            contents: bytemuck::cast_slice(&list),
            usage: wgpu::BufferUsages::INDEX,
          }),
        // A list is shorter than the finest level's, whose length fits `u32`.
        u32::try_from(list.len()).unwrap_or(u32::MAX),
      ));
    }

    Ok(Self {
      coarser,
      level_of: vec![0; grid.chunk_count() as usize],
      in_picture_levels: Vec::new(),
      chunks: ChunkCache::new(grid.chunk_count() as usize, reach.chunk_budget(&grid)),
      reach,
      whole_meters: reach.whole_meters(),
      horizon,
      horizon_placed: Vec::new(),
      horizon_in_picture: Vec::new(),
      // A `ChunkGrid` holds at most 255 quads a side, so six indices a quad fit `u32`.
      index_count: grid.quads_per_side() * grid.quads_per_side() * INDICES_PER_QUAD,
      grid,
      builder,
      uploads: UploadQueue::default(),
      fresh_things: Vec::new(),
      pipeline: picture_pipeline(&gpu.device, frame, sea, &grain, figures),
      grain,
      shadow_pipeline: shadow_pipeline(&gpu.device, shadows),
      index,
      offsets,
      placed: Vec::new(),
      in_picture: Vec::new(),
      casting: std::array::from_fn(|_| Vec::new()),
    })
  }

  /// How far from the camera whole chunks are drawn this frame, in meters. Nothing beyond
  /// it casts a shadow: the horizon is not drawn into the shadow maps.
  pub(crate) fn view_meters(&self) -> f64 {
    self.whole_meters
  }

  /// The bytes the ground holds on the GPU: the whole chunks kept, the horizon and the
  /// shared triangle lists.
  pub(crate) fn gpu_bytes(&self) -> u64 {
    let lists: u64 = self.coarser.iter().map(|(list, _)| list.size()).sum();
    let whole: u64 = (0..self.chunk_count())
      .filter_map(|position| self.chunks.get(position))
      .map(|buffers| buffers.vertices.size())
      .sum();

    whole + lists + self.index.size() + self.offsets.size() + self.horizon.bytes
  }

  /// The length of a chunk's side, in meters.
  pub(crate) fn chunk_meters(&self) -> f64 {
    f64::from(self.grid.chunk_tiles()) * self.grid.tile_meters()
  }

  /// How many chunks the map has.
  pub(crate) fn chunk_count(&self) -> usize {
    self.grid.chunk_count() as usize
  }

  /// The built chunks within the view distance this frame, nearest first.
  pub(crate) fn placed(&self) -> &[PlacedChunk] {
    &self.placed
  }

  /// Whether the chunk at `position` of the cache is kept.
  pub(crate) fn holds(&self, position: usize) -> bool {
    self.chunks.get(position).is_some()
  }

  /// What stands in the chunks uploaded since the last call, each with its chunk's
  /// position in the cache.
  pub(crate) fn take_things(&mut self) -> Vec<(usize, ChunkThings)> {
    std::mem::take(&mut self.fresh_things)
  }
}
