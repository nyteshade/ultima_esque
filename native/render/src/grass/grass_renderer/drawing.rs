//! Drawing the cells that were chosen.

use super::grass_renderer::{CellDraw, ClumpMesh, GrassRenderer};

impl GrassRenderer {
  /// Draws `draws` as copies of `clump`.
  fn draw_copies(pass: &mut wgpu::RenderPass<'_>, clump: &ClumpMesh, draws: &[CellDraw]) {
    if draws.is_empty() {
      return;
    }

    // `slice(..)` of a whole buffer cannot be out of bounds, and neither a clump's buffer
    // nor a cell's is ever made empty.
    pass.set_vertex_buffer(0, clump.vertices.slice(..));

    for draw in draws {
      pass.set_vertex_buffer(1, draw.instances.slice(..));
      pass.draw(0..clump.corners, draw.range.clone());
    }
  }

  /// Draws the frame's ground cover into `pass`, which must already have the frame's
  /// group bound as group 0.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.blade_draws.is_empty() && self.flower_draws.is_empty() {
      return;
    }

    pass.set_pipeline(&self.pipeline.pipeline);
    pass.set_bind_group(1, &self.pipeline.bind_group, &[]);
    Self::draw_copies(pass, &self.blades, &self.blade_draws);
    Self::draw_copies(pass, &self.flowers, &self.flower_draws);
  }
}
