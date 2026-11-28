//! Every kind of living thing, uploaded once.

use models::{Bone, LifeKind};
use wgpu::util::DeviceExt;

use super::life_gpu_vertex::LifeGpuVertex;
use crate::gpu::Gpu;
use crate::render_error::RenderError;

/// One rung of a kind as it lies in the store's buffers.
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

/// One kind of living thing as the store holds it.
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

/// Every kind of living thing at every rung, in one vertex buffer and one index buffer.
pub(super) struct LifeStore {
  /// Every corner of every rung of every kind.
  pub(super) vertices: wgpu::Buffer,
  /// Every triangle.
  pub(super) indices: wgpu::Buffer,
  /// Each kind, at its place in `LifeKind::ALL`.
  pub(super) kinds: Vec<StoredKind>,
}

impl LifeStore {
  /// Builds every kind at `quality` (1 is the stock budget) and uploads it.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`] if the meshes have more corners or triangles than
  /// 32-bit numbers reach.
  pub(super) fn new(gpu: &Gpu, quality: f64) -> Result<Self, RenderError> {
    let mut vertices: Vec<LifeGpuVertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut kinds = Vec::with_capacity(LifeKind::ALL.len());
    let too_many = |what: &'static str, count: usize| RenderError::UnsupportedWorld {
      what,
      found: count.to_string(),
      expected: "under 2^31",
    };

    for kind in LifeKind::ALL {
      let model = kind.model(quality, 0);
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

      kinds.push(StoredKind {
        bones: model.bones,
        rungs,
        extent,
      });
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
      kinds,
    })
  }
}
