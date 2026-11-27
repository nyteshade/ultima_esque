//! Drawing the things that were chosen.

use super::bucket::{Draw, PICTURE, PICTURE_FADING, is_culled};
use super::things_renderer::ThingsRenderer;
use crate::things::occlusion::OcclusionCull;
use crate::things::thing_instance::ThingInstance;

impl ThingsRenderer {
  /// The place among the culled draws of the first draw of `view`: the picture's are
  /// numbered in the order they are drawn, those of `PICTURE` first (`Buckets::drain`).
  fn first_culled_slot(&self, view: usize) -> u32 {
    let before = if view == PICTURE_FADING {
      self.draws.get(PICTURE).map_or(0, Vec::len)
    } else {
      0
    };

    // A frame makes far fewer than 2^32 draws.
    u32::try_from(before).unwrap_or(u32::MAX)
  }

  /// Draws `draws` of `view` into `pass` with whichever pipeline is already set: the
  /// closed part of each model's level, or its thin part when `sheets`. A view of the
  /// picture draws the copies culling kept, as many as the GPU counted; a shadow map's
  /// draws every copy chosen.
  fn draw_list(&self, pass: &mut wgpu::RenderPass<'_>, view: usize, draws: &[Draw], sheets: bool) {
    let mut bound = None;
    let culled = is_culled(view);
    let first_slot = self.first_culled_slot(view);

    for (slot, draw) in (first_slot..).zip(draws) {
      let Some(model) = self.store.get(draw.model) else {
        continue;
      };
      let Some(level) = model.levels.get(usize::from(draw.level)) else {
        continue;
      };
      let range = if sheets { &level.sheets } else { &level.solid };

      if range.is_empty() {
        continue;
      }

      if bound != Some(draw.model) {
        // `slice(..)` of a whole buffer cannot be out of bounds, and `ModelStore::add`
        // makes no empty buffer.
        pass.set_vertex_buffer(0, model.vertices.slice(..));
        pass.set_index_buffer(model.indices.slice(..), wgpu::IndexFormat::Uint32);
        bound = Some(draw.model);
      }

      if culled {
        let first = u64::from(draw.first) * size_of::<ThingInstance>() as u64;

        // The kept copies of a draw are where its chosen ones were, and `kept` has room for
        // as many as were chosen.
        pass.set_vertex_buffer(1, self.occlusion.kept.slice(first..));
        pass.draw_indexed_indirect(
          &self.occlusion.draws,
          OcclusionCull::arguments_at(slot, sheets),
        );
      } else {
        pass.draw_indexed(range.clone(), 0, draw.first..draw.first + draw.count);
      }
    }
  }

  /// Draws what one view was given with its two pipelines.
  fn draw_view(
    &self,
    pass: &mut wgpu::RenderPass<'_>,
    view: usize,
    solid: &wgpu::RenderPipeline,
    sheets: &wgpu::RenderPipeline,
  ) {
    let Some(draws) = self.draws.get(view).filter(|draws| !draws.is_empty()) else {
      return;
    };

    // The staged copies fit the buffer: `choose` makes it larger first when they do not.
    pass.set_vertex_buffer(1, self.instances.slice(..));
    pass.set_pipeline(solid);
    self.draw_list(pass, view, draws, false);
    pass.set_pipeline(sheets);
    self.draw_list(pass, view, draws, true);
  }

  /// Draws the things the camera sees into `pass`, which must already have the frame's
  /// group bound as group 0.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_bind_group(1, &self.grain.bind_group, &[]);
    self.draw_view(pass, PICTURE, &self.pipelines.solid, &self.pipelines.sheets);
    self.draw_view(
      pass,
      PICTURE_FADING,
      &self.pipelines.fading_solid,
      &self.pipelines.fading_sheets,
    );
  }

  /// Draws the things that may cast into shadow map `cascade` into `pass`, which must be
  /// that map's own pass (`ShadowMaps::begin_pass`).
  pub(crate) fn draw_casters(&self, pass: &mut wgpu::RenderPass<'_>, cascade: usize) {
    self.draw_view(
      pass,
      1 + cascade,
      &self.pipelines.shadow_solid,
      &self.pipelines.shadow_sheets,
    );
  }
}
