//! The horizon on the GPU: the whole map's ground at the coarsest level, in one buffer.

use std::sync::Arc;

use rules::GroundPalette;
use wgpu::util::DeviceExt;
use world::World;

use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::terrain::chunk_builder::ChunkBuilder;
use crate::terrain::chunk_grid::ChunkGrid;
use crate::terrain::horizon_mesh::HorizonMesh;

/// The horizon's ground on the GPU (`HorizonMesh`), built once when the world is opened and
/// kept: every chunk's part of it in one vertex buffer, drawn from one triangle list with
/// each part found by its first vertex.
pub(super) struct Horizon {
  /// Every chunk's part, chunk after chunk in `ChunkGrid::index_of` order.
  pub(super) vertices: wgpu::Buffer,
  /// The triangle list every part shares.
  pub(super) index: wgpu::Buffer,
  /// How many indices `index` holds.
  pub(super) index_count: u32,
  /// How many vertices each part has.
  pub(super) per_chunk: u32,
  /// Each part's lowest and highest vertex, in meters above sea level, by chunk position.
  pub(super) spans_meters: Vec<(f64, f64)>,
  /// The bytes the horizon holds on the GPU.
  pub(super) bytes: u64,
}

impl Horizon {
  /// Builds the horizon of `world` as `grid` cuts it, on as many threads as the chunk
  /// builder uses, and uploads it.
  ///
  /// # Errors
  ///
  /// As `HorizonMesh::build`, and [`RenderError::ChunkBuilderStopped`] if a thread that
  /// builds part of it stopped.
  pub(super) fn new(gpu: &Gpu, world: &Arc<World>, grid: &ChunkGrid) -> Result<Self, RenderError> {
    let palette = GroundPalette::new(&world.manifest)?;
    let chunks: Vec<_> = grid.chunks().collect();
    let workers = ChunkBuilder::workers_for_this_machine();
    let share = chunks.len().div_ceil(workers).max(1);
    let parts: Vec<Result<HorizonMesh, RenderError>> = std::thread::scope(|scope| {
      let handles: Vec<_> = chunks
        .chunks(share)
        .map(|run| {
          let palette = &palette;

          scope.spawn(move || {
            let mut part = HorizonMesh::empty(grid)?;

            for chunk in run {
              part.add_chunk(world, grid, palette, *chunk)?;
            }

            Ok(part)
          })
        })
        .collect();

      handles
        .into_iter()
        .zip(chunks.chunks(share))
        .map(|(handle, run)| {
          handle
            .join()
            .unwrap_or(Err(RenderError::ChunkBuilderStopped { pending: run.len() }))
        })
        .collect()
    });
    let mut mesh = HorizonMesh::empty(grid)?;

    for part in parts {
      let part = part?;

      mesh.vertices.extend(part.vertices);
      mesh.spans_meters.extend(part.spans_meters);
    }

    let indices = HorizonMesh::index(grid)?;
    let vertex_bytes: &[u8] = bytemuck::cast_slice(&mesh.vertices);
    let index_bytes: &[u8] = bytemuck::cast_slice(&indices);
    let bytes = (vertex_bytes.len() + index_bytes.len()) as u64;

    Ok(Self {
      vertices: gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
          label: Some("horizon vertices"),
          contents: vertex_bytes,
          usage: wgpu::BufferUsages::VERTEX,
        }),
      index: gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
          label: Some("horizon index"),
          contents: index_bytes,
          usage: wgpu::BufferUsages::INDEX,
        }),
      // The list names at most 65536 vertices six times over a cell: far below `u32`.
      index_count: u32::try_from(indices.len()).unwrap_or(u32::MAX),
      per_chunk: mesh.per_chunk,
      spans_meters: mesh
        .spans_meters
        .iter()
        .map(|(low, high)| (f64::from(*low), f64::from(*high)))
        .collect(),
      bytes,
    })
  }

  /// The first vertex of the part of the chunk at `position`, as a draw is given it.
  pub(super) fn base_vertex(&self, position: usize) -> Option<i32> {
    u32::try_from(position)
      .ok()
      .and_then(|position| position.checked_mul(self.per_chunk))
      .and_then(|first| i32::try_from(first).ok())
  }
}
