//! One mesh's corners and triangles on the GPU.

use wgpu::util::DeviceExt;

use crate::gpu::Gpu;

/// Indices that draw one triangle.
const INDICES_PER_TRIANGLE: u32 = 3;

/// A mesh that never changes, uploaded once: its corners and its triangles as 16-bit
/// indices.
pub(super) struct MeshBuffers {
  /// The corners.
  vertices: wgpu::Buffer,
  /// The triangles.
  indices: wgpu::Buffer,
  /// How many indices `indices` holds.
  index_count: u32,
}

impl MeshBuffers {
  /// Uploads a mesh of `corners` joined into triangles by `indices`.
  pub(super) fn new<T: bytemuck::Pod>(
    gpu: &Gpu,
    label: &str,
    corners: &[T],
    indices: &[u16],
  ) -> Self {
    let buffer = |contents, usage| {
      gpu
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
          label: Some(label),
          contents,
          usage,
        })
    };

    Self {
      vertices: buffer(bytemuck::cast_slice(corners), wgpu::BufferUsages::VERTEX),
      indices: buffer(bytemuck::cast_slice(indices), wgpu::BufferUsages::INDEX),
      // A mesh named by 16-bit indices has far fewer than 2^32 of them.
      index_count: u32::try_from(indices.len()).unwrap_or(0),
    }
  }

  /// How many triangles the mesh has.
  pub(super) fn triangles(&self) -> u32 {
    self.index_count / INDICES_PER_TRIANGLE
  }

  /// Draws the mesh `instances` times into `pass` with whichever pipeline is set. A mesh
  /// with no triangles, or no instances, draws nothing.
  pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, instances: u32) {
    if self.index_count == 0 || instances == 0 {
      return;
    }

    // `slice(..)` of a whole buffer cannot be out of bounds, and neither buffer is empty
    // when there are indices to draw.
    pass.set_vertex_buffer(0, self.vertices.slice(..));
    pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
    pass.draw_indexed(0..self.index_count, 0, 0..instances);
  }
}
