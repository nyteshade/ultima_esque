//! Every model's meshes on the GPU, uploaded once and drawn from by every copy.

use std::ops::Range;

use models::{LodChain, Mesh, Model};
use wgpu::util::DeviceExt;

use super::placed_thing::ModelId;
use super::thing_levels::THING_LEVELS;
use super::thing_vertex::ThingVertex;
use crate::gpu::Gpu;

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

/// Adds one mesh's corners and triangles to the lists a model is uploaded from, and says
/// where its indices went.
fn append(vertices: &mut Vec<ThingVertex>, indices: &mut Vec<u32>, mesh: &Mesh) -> Range<u32> {
  // A model has far fewer than 2^32 corners in all: `models::Mesh` itself indexes by `u32`.
  let count = |length: usize| u32::try_from(length).unwrap_or(u32::MAX);
  let first_vertex = count(vertices.len());
  let first_index = count(indices.len());

  vertices.extend(mesh.vertices.iter().map(ThingVertex::of));
  indices.extend(mesh.indices.iter().map(|corner| corner + first_vertex));

  first_index..count(indices.len())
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

/// Every model that has been handed over and is still in use, by its [`ModelId`].
///
/// A model a chunk hands over is held for as long as some chunk kept by the terrain names
/// it, and let go when the last of them is: each building is a model of its own, so a store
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
  }

  /// Notes that the frame itself handed `id` over, so it is never let go.
  pub(crate) fn pin(&mut self, id: ModelId) {
    if let Some(pinned) = self.pinned.get_mut(id.0 as usize) {
      *pinned = true;
    }
  }

  /// Notes that a kept chunk naming `id` was let go, and lets the model go when no kept
  /// chunk names it and the frame did not hand it over.
  pub(crate) fn release(&mut self, id: ModelId) {
    let place = id.0 as usize;
    let Some(users) = self.users.get_mut(place) else {
      return;
    };

    *users = users.saturating_sub(1);

    if *users == 0
      && !self.pinned.get(place).copied().unwrap_or(true)
      && let Some(gone) = self.models.get_mut(place).and_then(Option::take)
    {
      self.bytes = self
        .bytes
        .saturating_sub(gone.vertices.size() + gone.indices.size());
    }
  }

  /// Uploads `chain` under `id`, unless a model is already kept under it: a model is
  /// uploaded once, however many chunks name it.
  pub(crate) fn add(&mut self, gpu: &Gpu, id: ModelId, chain: &LodChain) {
    let place = id.0 as usize;

    if self.get(id).is_some() {
      return;
    }

    if self.models.len() <= place {
      self.models.resize_with(place + 1, || None);
      self.users.resize(place + 1, 0);
      self.pinned.resize(place + 1, false);
    }

    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut uploaded: Vec<LevelMesh> = Vec::with_capacity(THING_LEVELS);

    for rung in 0..THING_LEVELS {
      // A rung between two levels that the chain was not built with is its finer level,
      // drawn from the meshes already uploaded for it.
      let repeats = !chain.is_built_at(rung);
      let level = match uploaded.last() {
        Some(finer) if repeats => finer.clone(),
        _ => {
          let model = chain.rung(rung);

          LevelMesh {
            solid: append(&mut vertices, &mut indices, &model.solid),
            sheets: append(&mut vertices, &mut indices, &model.sheets),
          }
        }
      };

      uploaded.push(level);
    }

    let levels = std::array::from_fn(|rung| uploaded.get(rung).cloned().unwrap_or_default());
    let (radius, middle_height) = ball_of(&chain.levels[0]);
    let bounds = chain.levels[0]
      .bounds()
      .map_or(([0.0; 3], [0.0; 3]), |bounds| (bounds.min, bounds.max));

    // A buffer of no bytes cannot be bound, so a model with nothing in it keeps one unused
    // corner and no triangles.
    if vertices.is_empty() {
      vertices.push(bytemuck::Zeroable::zeroed());
    }

    if indices.is_empty() {
      indices.push(0);
    }

    let buffer = |label, contents: &[u8], usage| {
      gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
          label: Some(label),
          contents,
          usage,
        })
    };

    self.bytes +=
      (vertices.len() * size_of::<ThingVertex>() + indices.len() * size_of::<u32>()) as u64;

    if let Some(slot) = self.models.get_mut(place) {
      *slot = Some(StoredModel {
        vertices: buffer(
          "model vertices",
          bytemuck::cast_slice(&vertices),
          wgpu::BufferUsages::VERTEX,
        ),
        indices: buffer(
          "model indices",
          bytemuck::cast_slice(&indices),
          wgpu::BufferUsages::INDEX,
        ),
        levels,
        radius,
        middle_height,
        bounds,
      });
    }
  }
}
