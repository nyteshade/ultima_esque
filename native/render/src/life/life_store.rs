//! Every model of every kind of living thing, uploaded once.

use models::{Bone, LifeKind};
use wgpu::util::DeviceExt;

use super::life_gpu_vertex::LifeGpuVertex;
use crate::gpu::Gpu;
use crate::render_error::RenderError;

/// One rung of a model as it lies in the store's buffers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct StoredRung {
  /// The nearest distance the rung is drawn from, in metres, in the picture the levels
  /// are worked out for.
  pub(super) from_metres: f64,
  /// Where the rung's corners begin in the vertex buffer.
  pub(super) base_vertex: i32,
  /// Where its triangles begin in the index buffer, and how many indices they take.
  pub(super) first_index: u32,
  /// See [`StoredRung::first_index`].
  pub(super) index_count: u32,
}

/// One model of one kind of living thing as the store holds it: a person's hair style, or
/// the one model every other kind has.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct StoredKind {
  /// Its bones.
  pub(super) bones: Vec<Bone>,
  /// Its rungs, nearest first.
  pub(super) rungs: Vec<StoredRung>,
  /// The furthest any part of it is from its own origin at rest, in metres: the radius of
  /// a ball that holds it however it stands, with room for its limbs to swing.
  pub(super) extent: f64,
}

/// Every model of every kind at every rung, in one vertex buffer and one index buffer.
pub(super) struct LifeStore {
  /// Every corner of every rung of every model.
  pub(super) vertices: wgpu::Buffer,
  /// Every triangle.
  pub(super) indices: wgpu::Buffer,
  /// Each model, at its place in [`LifeStore::models`].
  pub(super) models: Vec<StoredKind>,
  /// Where each kind's models begin in `models`, and how many it has: a person has one for
  /// each hair style, every other kind one.
  pub(super) first_model: Vec<usize>,
}

impl LifeStore {
  /// Builds every model of every kind at `quality` (1 is the stock budget) and uploads
  /// them.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] if the meshes have more corners or triangles than
  /// 32-bit numbers reach.
  pub(super) fn new(gpu: &Gpu, quality: f64) -> Result<Self, RenderError> {
    let mut vertices: Vec<LifeGpuVertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut models = Vec::new();
    let mut first_model = Vec::with_capacity(LifeKind::ALL.len());
    let too_many = |what: &'static str, count: usize| RenderError::UnsupportedWorld {
      what,
      found: count.to_string(),
      expected: "under 2^31",
    };

    for kind in LifeKind::ALL {
      first_model.push(models.len());

      for variant in 0..kind.variants() {
        let model = kind.model(quality, variant);
        let rest = model.rest();
        let extent = model.rungs.first().map_or(0.0, |rung| {
          rung
            .mesh
            .vertices
            .iter()
            .map(|vertex| {
              let pivot = rest
                .get(usize::from(vertex.bone))
                .copied()
                .unwrap_or_default();
              let [x, y, z] = vertex.position.map(f64::from);

              (x + pivot.x).hypot(y + pivot.y).hypot(z + pivot.z)
            })
            .fold(0.0, f64::max)
        });
        let mut rungs = Vec::with_capacity(model.rungs.len());

        for rung in &model.rungs {
          let base_vertex = i32::try_from(vertices.len())
            .map_err(|_| too_many("living things' corners", vertices.len()))?;
          let first_index = u32::try_from(indices.len())
            .map_err(|_| too_many("living things' triangles", indices.len()))?;

          vertices.extend(rung.mesh.vertices.iter().map(|vertex| {
            let rest = rest
              .get(usize::from(vertex.bone))
              .copied()
              .unwrap_or_default();

            LifeGpuVertex::of(vertex, rest)
          }));
          indices.extend_from_slice(&rung.mesh.indices);
          rungs.push(StoredRung {
            from_metres: rung.from_metres,
            base_vertex,
            first_index,
            index_count: u32::try_from(rung.mesh.indices.len())
              .map_err(|_| too_many("a rung's triangles", rung.mesh.indices.len()))?,
          });
        }

        models.push(StoredKind {
          bones: model.bones,
          rungs,
          extent,
        });
      }
    }

    Ok(Self {
      vertices: gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
          label: Some("living things' corners"),
          contents: bytemuck::cast_slice(&vertices),
          usage: wgpu::BufferUsages::VERTEX,
        }),
      indices: gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
          label: Some("living things' triangles"),
          contents: bytemuck::cast_slice(&indices),
          usage: wgpu::BufferUsages::INDEX,
        }),
      models,
      first_model,
    })
  }

  /// The model of `kind` that `variant` names, with its place in [`LifeStore::models`], or
  /// the kind's first model for a variant it does not have.
  pub(super) fn model(&self, kind: LifeKind, variant: u8) -> Option<(usize, &StoredKind)> {
    let first = *self.first_model.get(kind.number())?;
    let count = kind.variants();
    let at = usize::from(variant).min(usize::from(count).saturating_sub(1));
    let number = first + at;

    self.models.get(number).map(|model| (number, model))
  }
}
