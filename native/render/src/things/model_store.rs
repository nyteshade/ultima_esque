//! Every model's meshes on the GPU, uploaded once and drawn from by every copy.

use std::ops::Range;
use std::time::{Duration, Instant};

use models::{LodChain, Mesh, Model};

use super::placed_thing::ModelId;
use super::thing_levels::THING_LEVELS;
use super::thing_vertex::ThingVertex;
use crate::gpu::Gpu;
use crate::render_error::RenderError;

/// One level of one model on the GPU: where its two meshes are in the model's buffers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct LevelMesh {
  /// The indices of everything closed, drawn with back faces left out.
  pub(crate) solid: Range<u32>,
  /// The indices of everything thin, drawn from both sides.
  pub(crate) sheets: Range<u32>,
}

impl LevelMesh {
  /// How many triangles the level has.
  pub(crate) fn triangles(&self) -> u64 {
    /// Indices that draw one triangle.
    const INDICES_PER_TRIANGLE: u32 = 3;

    // `Range<u32>` has no length of its own type; an end is never before its start here.
    let indices = (self.solid.end - self.solid.start) + (self.sheets.end - self.sheets.start);

    u64::from(indices / INDICES_PER_TRIANGLE)
  }
}

/// One model on the GPU at all its levels.
pub(crate) struct StoredModel {
  /// Every level's vertices, one level after another.
  pub(crate) vertices: wgpu::Buffer,
  /// Every level's triangles; each index already counts from the start of `vertices`.
  pub(crate) indices: wgpu::Buffer,
  /// Where each level is in `indices`, the finest first.
  pub(crate) levels: [LevelMesh; THING_LEVELS],
  /// How far the furthest corner of the model is from the point `middle_height` above its
  /// origin, in meters at scale 1: the ball that holds it, for leaving it out of a view.
  pub(crate) radius: f64,
  /// Height of the middle of the model above its origin, in meters at scale 1.
  pub(crate) middle_height: f64,
  /// The box the model fills at its finest, in meters at scale 1 from its origin: its
  /// lowest and its highest east, up and south.
  pub(crate) bounds: ([f64; 3], [f64; 3]),
}

/// Where each of a chain's rungs lies in the model's lists: its solid triangles and its
/// sheets, each as a span of the indices, and how many corners and indices there are in all.
/// A rung the chain was not built at repeats the finer one before it.
fn lay_out(chain: &LodChain) -> (Vec<LevelMesh>, usize, usize) {
  // A model has far fewer than 2^32 corners in all: `models::Mesh` itself indexes by `u32`.
  let count = |length: usize| u32::try_from(length).unwrap_or(u32::MAX);
  let mut levels: Vec<LevelMesh> = Vec::with_capacity(THING_LEVELS);
  let (mut corners, mut indices) = (0_usize, 0_usize);

  for rung in 0..THING_LEVELS {
    let level = match levels.last() {
      Some(finer) if !chain.is_built_at(rung) => finer.clone(),
      _ => {
        let model = chain.rung(rung);
        let mut span = |mesh: &Mesh| {
          let first = count(indices);

          indices += mesh.indices.len();
          corners += mesh.vertices.len();

          first..count(indices)
        };

        LevelMesh {
          solid: span(&model.solid),
          sheets: span(&model.sheets),
        }
      }
    };

    levels.push(level);
  }

  (levels, corners, indices)
}

/// Bytes in one corner as the GPU stores it.
const CORNER_BYTES: usize = size_of::<ThingVertex>();

/// Bytes in one index.
const INDEX_BYTES: usize = size_of::<u32>();

/// Writes every built rung's corners as the GPU stores them into `corners`, and its
/// triangles into `indices`, each index counted from the start of `corners`, in the order
/// [`lay_out`] gave them their places. Both are the bytes of buffers made to hold at least
/// that; what is over is left as it is.
fn fill(chain: &LodChain, corners: wgpu::WriteOnly<'_, [u8]>, indices: wgpu::WriteOnly<'_, [u8]>) {
  let mut corner_slots = corners.into_chunks::<CORNER_BYTES>().0.into_iter();
  let mut index_slots = indices.into_chunks::<INDEX_BYTES>().0.into_iter();
  let mut first_corner = 0_u32;
  let mut put = |mesh: &Mesh| {
    // The mesh's own list first: `zip` asks its first side for an item before the second,
    // and a slot taken from the buffer's side after the mesh has run out would be lost.
    for (vertex, slot) in mesh.vertices.iter().zip(corner_slots.by_ref()) {
      slot.write(bytemuck::cast::<ThingVertex, [u8; CORNER_BYTES]>(
        ThingVertex::of(vertex),
      ));
    }

    for (corner, slot) in mesh.indices.iter().zip(index_slots.by_ref()) {
      slot.write((corner + first_corner).to_ne_bytes());
    }

    first_corner += u32::try_from(mesh.vertices.len()).unwrap_or(u32::MAX);
  };

  for rung in 0..THING_LEVELS {
    if rung == 0 || chain.is_built_at(rung) {
      let model = chain.rung(rung);

      put(&model.solid);
      put(&model.sheets);
    }
  }
}

/// A buffer of `bytes` bytes (at least `least`, as a buffer of no bytes cannot be bound),
/// made mapped for writing.
fn mapped_buffer(
  gpu: &Gpu,
  label: &str,
  usage: wgpu::BufferUsages,
  bytes: usize,
  least: usize,
) -> wgpu::Buffer {
  // A buffer mapped at creation must be a whole number of words long.
  let size =
    (bytes.max(least) as wgpu::BufferAddress).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT);

  gpu.device.create_buffer(&wgpu::BufferDescriptor {
    label: Some(label),
    size,
    usage,
    mapped_at_creation: true,
  })
}

/// The ball that holds a model: its radius about the point half its height above its
/// origin, and that height. A model with nothing in it has no size.
fn ball_of(model: &Model) -> (f64, f64) {
  let Some(bounds) = model.bounds() else {
    return (0.0, 0.0);
  };
  let middle = (bounds.min[1] + bounds.max[1]) / 2.0;
  let furthest = |axis: usize, about: f64| {
    (bounds.min[axis] - about)
      .abs()
      .max((bounds.max[axis] - about).abs())
  };
  let (east, up, south) = (furthest(0, 0.0), furthest(1, middle), furthest(2, 0.0));

  ((east * east + up * up + south * south).sqrt(), middle)
}

/// How long a model no kept chunk names is kept before it is let go. A walker who turns
/// back, or a flight that circles, brings back the chunks it left within a few seconds, and
/// building the models of a town again cost hundreds of megabytes of copying on the frame's
/// own thread. Half a minute covers turning round at a walk without holding every town a
/// long flight has passed.
const MODEL_REST: Duration = Duration::from_secs(30);

/// Every model that has been handed over and is still in use, by its [`ModelId`].
///
/// A model a chunk hands over is held for as long as some chunk kept by the terrain names
/// it, and let go [`MODEL_REST`] after the last of them is: each building is a model of its own, so a store
/// that kept everything ever met would grow with every town the camera passes. A chunk that
/// comes back hands its models over again. A model the frame hands over itself (a door, a
/// mill's sails, a model looked at alone) is kept for good.
#[derive(Default)]
pub(crate) struct ModelStore {
  /// The models, each at the place its number names; `None` for a number not met yet, or
  /// let go.
  models: Vec<Option<StoredModel>>,
  /// How many kept chunks name each model.
  users: Vec<u32>,
  /// Whether each model was handed over by the frame, and so is never let go.
  pinned: Vec<bool>,
  /// When each model that no kept chunk names any more was last named, or `None` while
  /// one does (or it was never named): it is let go only once it has rested
  /// [`MODEL_REST`] unnamed, so a chunk that goes and comes back finds it still there.
  idle_since: Vec<Option<Instant>>,
  /// The bytes every model held takes on the GPU.
  bytes: u64,
}

impl ModelStore {
  /// The model `id` names, if it has been handed over.
  pub(crate) fn get(&self, id: ModelId) -> Option<&StoredModel> {
    self.models.get(id.0 as usize).and_then(Option::as_ref)
  }

  /// How many numbers the store has room for: one more than the largest handed over.
  pub(crate) fn len(&self) -> usize {
    self.models.len()
  }

  /// How many models are held, and the bytes they take on the GPU.
  pub(crate) fn held(&self) -> (usize, u64) {
    (self.models.iter().flatten().count(), self.bytes)
  }

  /// Notes that one more kept chunk names `id`.
  pub(crate) fn hold(&mut self, id: ModelId) {
    if let Some(users) = self.users.get_mut(id.0 as usize) {
      *users += 1;
    }

    if let Some(idle) = self.idle_since.get_mut(id.0 as usize) {
      *idle = None;
    }
  }

  /// Notes that the frame itself handed `id` over, so it is never let go.
  pub(crate) fn pin(&mut self, id: ModelId) {
    if let Some(pinned) = self.pinned.get_mut(id.0 as usize) {
      *pinned = true;
    }
  }

  /// Notes that a kept chunk naming `id` was let go. When no kept chunk names it any more
  /// and the frame did not hand it over, it starts to rest, and goes once it has rested
  /// [`MODEL_REST`] (`settle`).
  pub(crate) fn release(&mut self, id: ModelId, now: Instant) {
    let place = id.0 as usize;
    let Some(users) = self.users.get_mut(place) else {
      return;
    };

    *users = users.saturating_sub(1);

    if *users == 0 {
      self.rest(id, now);
    }
  }

  /// Starts `id` resting from `now` if no kept chunk names it and the frame did not hand
  /// it over: for a model uploaded for a chunk that was let go before its things were kept.
  pub(crate) fn rest(&mut self, id: ModelId, now: Instant) {
    let place = id.0 as usize;
    let named = self.users.get(place).is_none_or(|users| *users > 0);
    let pinned = self.pinned.get(place).copied().unwrap_or(true);

    if !named
      && !pinned
      && let Some(idle) = self.idle_since.get_mut(place)
    {
      idle.get_or_insert(now);
    }
  }

  /// Lets go of every model that has rested [`MODEL_REST`] by `now`.
  pub(crate) fn settle(&mut self, now: Instant) {
    for (place, idle) in self.idle_since.iter_mut().enumerate() {
      if idle.is_some_and(|since| now.duration_since(since) >= MODEL_REST) {
        *idle = None;

        if let Some(gone) = self.models.get_mut(place).and_then(Option::take) {
          self.bytes = self
            .bytes
            .saturating_sub(gone.vertices.size() + gone.indices.size());
        }
      }
    }
  }

  /// Uploads `chain` under `id`, unless a model is already kept under it: a model is
  /// uploaded once, however many chunks name it. Returns the bytes uploaded, 0 for a model
  /// already kept.
  ///
  /// # Errors
  ///
  /// [`RenderError::MappedRange`] if a new buffer's bytes cannot be written.
  pub(crate) fn add(
    &mut self,
    gpu: &Gpu,
    id: ModelId,
    chain: &LodChain,
  ) -> Result<u64, RenderError> {
    let place = id.0 as usize;

    if self.get(id).is_some() {
      return Ok(0);
    }

    if self.models.len() <= place {
      self.models.resize_with(place + 1, || None);
      self.users.resize(place + 1, 0);
      self.pinned.resize(place + 1, false);
      self.idle_since.resize(place + 1, None);
    }

    let (uploaded, corner_count, index_count) = lay_out(chain);
    let levels = std::array::from_fn(|rung| uploaded.get(rung).cloned().unwrap_or_default());
    let (radius, middle_height) = ball_of(&chain.levels[0]);
    let bounds = chain.levels[0]
      .bounds()
      .map_or(([0.0; 3], [0.0; 3]), |bounds| (bounds.min, bounds.max));
    let corner_bytes = corner_count * CORNER_BYTES;
    let index_bytes = index_count * INDEX_BYTES;
    // The corners and the triangles are written straight into the buffers the GPU reads,
    // with no list of them made first: for a building, tens of megabytes copied once
    // instead of twice on the frame's own thread.
    let vertices = mapped_buffer(
      gpu,
      "model vertices",
      wgpu::BufferUsages::VERTEX,
      corner_bytes,
      CORNER_BYTES,
    );
    let indices = mapped_buffer(
      gpu,
      "model indices",
      wgpu::BufferUsages::INDEX,
      index_bytes,
      INDEX_BYTES,
    );

    {
      let mut corners = vertices
        .get_mapped_range_mut(..)
        .map_err(RenderError::MappedRange)?;
      let mut triangles = indices
        .get_mapped_range_mut(..)
        .map_err(RenderError::MappedRange)?;

      fill(chain, corners.slice(..), triangles.slice(..));
    }

    vertices.unmap();
    indices.unmap();

    let sent = vertices.size() + indices.size();

    self.bytes += sent;

    if let Some(slot) = self.models.get_mut(place) {
      *slot = Some(StoredModel {
        vertices,
        indices,
        levels,
        radius,
        middle_height,
        bounds,
      });
    }

    Ok(sent)
  }
}
