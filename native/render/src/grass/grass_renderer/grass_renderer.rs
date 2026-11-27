//! Ground cover on the GPU: the two clumps uploaded once, every cell's clumps drawn by
//! instance.

use std::collections::{BTreeMap, VecDeque};
use std::ops::Range;
use std::sync::Arc;

use rules::grass::{COVER_KINDS, GrassCell, GrassCells, blade_clump_shape, flower_clump_shape};
use wgpu::util::DeviceExt;
use world::World;

use super::pipelines::GrassPipeline;
use crate::gpu::Gpu;
use crate::grass::built_cell::{BuiltCell, CellKey};
use crate::grass::cell_builder::CellBuilder;
use crate::grass::clump_overhang::clump_overhang;
use crate::grass::clump_vertex::{ClumpVertex, clump_vertices};
use crate::grass::far_blocks::FarBlocks;
use crate::grass::grass_tier::{GrassTier, PatchKey};
use crate::render_error::RenderError;
use crate::scene::FrameUniform;
use crate::things::ThingSource;

/// One of the two clumps every clump of ground cover is a copy of, on the GPU.
pub(super) struct ClumpMesh {
  /// Its corners, three to a triangle.
  pub(super) vertices: wgpu::Buffer,
  /// How many corners there are.
  pub(super) corners: u32,
}

impl ClumpMesh {
  /// Uploads a clump.
  fn new(gpu: &Gpu, label: &str, vertices: &[ClumpVertex]) -> Self {
    Self {
      vertices: gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
          label: Some(label),
          contents: bytemuck::cast_slice(vertices),
          usage: wgpu::BufferUsages::VERTEX,
        }),
      // A clump is a few dozen triangles.
      corners: u32::try_from(vertices.len()).unwrap_or(u32::MAX),
    }
  }
}

/// One patch that is kept, on the GPU.
pub(super) struct HeldCell {
  /// Its clumps, or `None` where nothing grows: the sea, a beach, bare rock.
  pub(super) instances: Option<wgpu::Buffer>,
  /// Where the clumps of each of `COVER_KINDS` are in `instances`.
  pub(super) ranges: [Range<u32>; COVER_KINDS.len()],
  /// Height of the lowest root, in meters above sea level.
  pub(super) low: f64,
  /// Height the tallest clump can reach, in meters above sea level.
  pub(super) high: f64,
}

/// One draw of a frame: some of one cell's clumps of one kind.
pub(super) struct CellDraw {
  /// The cell's clumps.
  pub(super) instances: wgpu::Buffer,
  /// Which of them to draw.
  pub(super) range: Range<u32>,
}

/// Grass, wildflowers and crops round the avatar.
///
/// The ground is split into cells, which `rules::grass::GrassCells` keeps as the focus
/// moves, and into blocks of cells that reach further and hold only the clumps that
/// stand that far ([`FarBlocks`], [`GrassTier`]). A patch's clumps are scattered on other
/// threads ([`CellBuilder`]), uploaded once and drawn until the patch is let go: nothing
/// about a clump is worked out again from one frame to the next. Each frame the patches
/// in view are chosen and of each only as many clumps are sent as the cover's fade leaves
/// standing there.
pub(crate) struct GrassRenderer {
  /// The pipeline and what it is told each frame.
  pub(super) pipeline: GrassPipeline,
  /// The clump of blades grass and crops are copies of.
  pub(super) blades: ClumpMesh,
  /// The stand of flowers wildflowers are copies of.
  pub(super) flowers: ClumpMesh,
  /// Which cells there are: the rule.
  pub(super) cells: GrassCells,
  /// Which blocks of the far field there are.
  pub(super) blocks: FarBlocks,
  /// For each tier, the patch the focus was in when that tier last had nothing more to
  /// fill: until the focus leaves that patch the tier has nothing to say.
  pub(super) settled: [Option<CellKey>; GrassTier::ALL.len()],
  /// The threads that scatter cells.
  pub(super) builder: CellBuilder,
  /// The patches kept whose clumps have not been uploaded yet.
  pub(super) awaited: Vec<PatchKey>,
  /// Patches that are built and waiting their turn to go to the GPU, the earliest
  /// finished first.
  pub(super) uploads: VecDeque<(PatchKey, BuiltCell)>,
  /// The patches on the GPU.
  pub(super) held: BTreeMap<PatchKey, HeldCell>,
  /// This frame's draws of copies of the blades.
  pub(super) blade_draws: Vec<CellDraw>,
  /// This frame's draws of copies of the flowers.
  pub(super) flower_draws: Vec<CellDraw>,
  /// The map's width and depth, in meters.
  pub(super) map_meters: (f64, f64),
  /// The size of one cell of ground cover on this map.
  pub(super) cell: GrassCell,
  /// How many cells the map is across and down.
  pub(super) cells_across: [f64; 2],
  /// How far a clump can reach beyond its own cell, in meters (`clump_overhang`).
  pub(super) overhang: f64,
}

impl GrassRenderer {
  /// Builds the pipeline, uploads the two clumps and starts the threads that scatter
  /// cells of `world`, whose map is `map_meters` wide and deep, clear of what `land` has
  /// built on (`None`: nothing). No cell is built yet.
  ///
  /// # Errors
  ///
  /// [`RenderError::CellBuilderStopped`] when the system will not start a thread.
  pub(crate) fn new(
    gpu: &Gpu,
    world: &Arc<World>,
    frame: &FrameUniform,
    map_meters: (f64, f64),
    land: Option<Arc<dyn ThingSource>>,
  ) -> Result<Self, RenderError> {
    let blades = clump_vertices(&blade_clump_shape());
    let flowers = clump_vertices(&flower_clump_shape());
    let cell = GrassCell::of(&world.manifest);

    Ok(Self {
      pipeline: GrassPipeline::new(&gpu.device, frame, cell),
      overhang: clump_overhang(&[&blades, &flowers]),
      blades: ClumpMesh::new(gpu, "grass blades", &blades),
      flowers: ClumpMesh::new(gpu, "grass flowers", &flowers),
      cells: GrassCells::of(cell),
      blocks: FarBlocks::of(cell),
      settled: [None; GrassTier::ALL.len()],
      builder: CellBuilder::new(world, land, CellBuilder::WORKERS)?,
      awaited: Vec::new(),
      uploads: VecDeque::new(),
      held: BTreeMap::new(),
      blade_draws: Vec::new(),
      flower_draws: Vec::new(),
      map_meters,
      cell,
      cells_across: BuiltCell::cells_across(&world.manifest),
    })
  }
}
