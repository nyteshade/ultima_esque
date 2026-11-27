//! Things on the land on the GPU: every model uploaded once, every copy drawn by instance.

use super::bucket::{Buckets, Draw, VIEWS};
use super::pipelines::ThingPipelines;
use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::scene::FrameUniform;
use crate::shadow::{GroundSpan, ShadowMaps};
use crate::things::grain_group::GrainGroup;
use crate::things::model_store::ModelStore;
use crate::things::occlusion::{CullRecord, OcclusionCull};
use crate::things::placed_thing::{ChunkThings, PlacedThing};
use crate::things::thing_instance::ThingInstance;
use crate::things::thing_levels::{LevelFade, ThingLevels};

/// One thing standing in a chunk, with what is worked out once from its model.
#[derive(Debug, Clone, Copy)]
pub(super) struct Held {
  /// The thing as it was handed over.
  pub(super) thing: PlacedThing,
  /// Radius of the ball that holds it, in meters.
  pub(super) radius: f32,
  /// Height of that ball's middle above the thing's origin, in meters.
  pub(super) middle: f32,
  /// The box its model fills at its scale, in meters from its origin before it is turned:
  /// its lowest and its highest east, up and south. What its level of detail is chosen by.
  pub(super) bounds: ([f32; 3], [f32; 3]),
}

/// What stands in one chunk.
pub(super) struct ChunkOfThings {
  /// The things, the widest first: from far off only the first few are wide enough on
  /// screen to be drawn, and the rest of the list is not looked at.
  pub(super) things: Vec<Held>,
  /// Each thing's level of detail from frame to frame, beside it in `things`.
  pub(super) fades: Vec<LevelFade>,
  /// The lowest any thing reaches, in meters above sea level.
  pub(super) lowest: f64,
  /// The highest any thing reaches, in meters above sea level.
  pub(super) highest: f64,
  /// The furthest any thing reaches beyond the chunk's own edges, in meters.
  pub(super) overhang: f64,
  /// Every model the chunk names, held in the store while the chunk is kept.
  pub(super) models: Vec<crate::things::placed_thing::ModelId>,
}

/// Everything that stands on the land: trees, rocks, buildings.
///
/// A chunk's things arrive with its ground, from the same builder threads, and go when the
/// ground goes. Each frame every thing that may be seen is given a level of detail by its
/// size on screen and sorted with the other copies of the same model and level, so that a
/// model's level is one draw however many copies there are.
pub(crate) struct ThingsRenderer {
  /// Every model's meshes.
  pub(super) store: ModelStore,
  /// What stands in each chunk, by the chunk's position in the terrain's cache.
  pub(super) chunks: Vec<Option<ChunkOfThings>>,
  /// The pipelines.
  pub(super) pipelines: ThingPipelines,
  /// The grain of every surface, which the picture's pipelines read.
  pub(super) grain: GrainGroup,
  /// This frame's copies, for every view.
  pub(super) instances: wgpu::Buffer,
  /// How many copies `instances` has room for.
  pub(super) capacity: usize,
  /// The copies being sorted this frame.
  pub(super) buckets: Buckets,
  /// The copies in the order they are sent to the GPU.
  pub(super) staged: Vec<ThingInstance>,
  /// The picture's copies, as the culling shader is told them.
  pub(super) culled: Vec<CullRecord>,
  /// Leaves out of the picture what the last frame's surfaces hid.
  pub(super) occlusion: OcclusionCull,
  /// What each view draws this frame.
  pub(super) draws: [Vec<Draw>; VIEWS],
  /// The rule levels of detail are chosen by.
  pub(super) levels: ThingLevels,
  /// The number of the frame being chosen: one more each frame.
  pub(super) frame: u32,
}

/// The number of the first frame chosen. Not 0, which a thing that was never drawn keeps
/// as the frame it was last seen in (`LevelFade`).
pub(super) const FIRST_FRAME: u32 = 1;

/// The fewest copies the instance buffer has room for: a forest's worth, so that the
/// buffer is seldom remade.
const FEWEST_COPIES: usize = 16_384;

/// A buffer for `capacity` copies.
pub(super) fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
  device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("thing instances"),
    size: (capacity * size_of::<ThingInstance>()) as wgpu::BufferAddress,
    // Read as vertices by the shadow maps, and by the culling shader for the picture.
    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  })
}

impl ThingsRenderer {
  /// Builds the pipelines. Nothing stands anywhere yet. `chunk_count` is how many chunks
  /// the map has and `detail` how far off each level of detail is kept
  /// (`ThingLevels::new`); `depth` is the picture's depth buffer, `size` pixels, from which
  /// what hides what is worked out.
  ///
  /// # Errors
  ///
  /// [`RenderError::TextureBytes`] if a surface's grain is not the size it was painted for.
  pub(crate) fn new(
    gpu: &Gpu,
    frame: &FrameUniform,
    shadows: &ShadowMaps,
    chunk_count: usize,
    detail: f64,
    (depth, size): (&wgpu::TextureView, (u32, u32)),
  ) -> Result<Self, RenderError> {
    let grain = GrainGroup::new(gpu)?;

    Ok(Self {
      store: ModelStore::default(),
      chunks: (0..chunk_count).map(|_| None).collect(),
      pipelines: ThingPipelines::new(&gpu.device, frame, shadows, &grain),
      grain,
      instances: instance_buffer(&gpu.device, FEWEST_COPIES),
      capacity: FEWEST_COPIES,
      buckets: Buckets::default(),
      staged: Vec::new(),
      culled: Vec::new(),
      occlusion: OcclusionCull::new(&gpu.device, depth, size),
      draws: std::array::from_fn(|_| Vec::new()),
      levels: ThingLevels::new(detail),
      frame: FIRST_FRAME,
    })
  }

  /// Follows the picture to a new size and a new depth buffer.
  pub(crate) fn resize(
    &mut self,
    device: &wgpu::Device,
    depth: &wgpu::TextureView,
    size: (u32, u32),
  ) {
    self.occlusion.resize(device, depth, size);
  }

  /// Records the culling of the picture's copies, before the picture is drawn.
  pub(crate) fn cull(&self, encoder: &mut wgpu::CommandEncoder) {
    self.occlusion.dispatch(encoder);
  }

  /// Records the building of what the next frame culls by, once this frame's picture is
  /// drawn.
  pub(crate) fn remember_surfaces(&self, encoder: &mut wgpu::CommandEncoder) {
    self.occlusion.build_hi_z(encoder);
  }

  /// The models' own store, for handing over a model no chunk names.
  pub(crate) fn store_mut(&mut self) -> &mut ModelStore {
    &mut self.store
  }

  /// Takes in what stands in the chunk at `position` of the terrain's cache: uploads the
  /// models not met before and keeps the things, the widest first.
  pub(crate) fn keep(&mut self, gpu: &Gpu, position: usize, built: ChunkThings) {
    // A chunk kept again lets go of what it named before.
    if let Some(Some(old)) = self.chunks.get_mut(position).map(Option::take) {
      for id in old.models {
        self.store.release(id);
      }
    }

    for (id, chain) in &built.models {
      self.store.add(gpu, *id, chain);
      self.store.hold(*id);
    }

    let models = built.models.iter().map(|(id, _)| *id).collect();

    let mut things: Vec<Held> = built
      .things
      .into_iter()
      .filter_map(|thing| {
        let model = self.store.get(thing.model)?;
        let scale = f64::from(thing.scale);

        let scaled = |corner: [f64; 3]| corner.map(|part| crate::narrow(part * scale));

        Some(Held {
          thing,
          radius: crate::narrow(model.radius * scale),
          middle: crate::narrow(model.middle_height * scale),
          bounds: (scaled(model.bounds.0), scaled(model.bounds.1)),
        })
      })
      .collect();

    things.sort_by(|a, b| b.radius.total_cmp(&a.radius));

    let mut lowest = f64::INFINITY;
    let mut highest = f64::NEG_INFINITY;
    let mut overhang = 0.0_f64;

    for held in &things {
      let middle = f64::from(held.thing.place[1] + held.middle);
      let radius = f64::from(held.radius);

      lowest = lowest.min(middle - radius);
      highest = highest.max(middle + radius);
      overhang = overhang.max(radius);
    }

    if let Some(slot) = self.chunks.get_mut(position) {
      *slot = Some(ChunkOfThings {
        fades: vec![LevelFade::default(); things.len()],
        things,
        lowest,
        highest,
        overhang,
        models,
      });
    }
  }

  /// Lets go of what stands in every chunk `held` says the terrain no longer keeps, and of
  /// every model no kept chunk names any more.
  pub(crate) fn let_go(&mut self, held: impl Fn(usize) -> bool) {
    for (position, chunk) in self.chunks.iter_mut().enumerate() {
      if chunk.is_some() && !held(position) {
        for id in chunk.take().map(|chunk| chunk.models).unwrap_or_default() {
          self.store.release(id);
        }
      }
    }
  }

  /// How many models are held, and the bytes they take on the GPU.
  pub(crate) fn models_held(&self) -> (usize, u64) {
    self.store.held()
  }

  /// `span` widened to hold everything that stands in the chunks kept: the shadow maps
  /// must reach as high as the tallest tree, not only the ground under it.
  pub(crate) fn span(&self, span: GroundSpan) -> GroundSpan {
    self
      .chunks
      .iter()
      .flatten()
      .filter(|chunk| !chunk.things.is_empty())
      .fold(span, |span, chunk| span.with(chunk.lowest, chunk.highest))
  }
}
