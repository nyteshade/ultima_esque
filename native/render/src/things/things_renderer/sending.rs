//! Sending a frame's chosen copies to the GPU.

use super::bucket::{PICTURE, PICTURE_FADING};
use super::choosing::ThingsView;
use super::things_renderer::{ThingsRenderer, instance_buffer};
use crate::gpu::Gpu;
use crate::scene::SceneReport;

impl ThingsRenderer {
  /// Sends the staged copies to the GPU, making the buffer larger first if they do not
  /// fit, gets the picture's copies ready to be culled (`OcclusionCull`), and counts what
  /// the draws come to. The picture's figures are of the copies chosen, before any is left
  /// out as hidden: what the GPU leaves out is not read back.
  pub(super) fn send(&mut self, gpu: &Gpu, view: &ThingsView<'_>, report: &mut SceneReport) {
    if self.staged.len() > self.capacity {
      self.capacity = self.staged.len().next_power_of_two();
      self.instances = instance_buffer(&gpu.device, self.capacity);
    }

    if !self.staged.is_empty() {
      gpu
        .queue
        .write_buffer(&self.instances, 0, bytemuck::cast_slice(&self.staged));
    }

    let mut arguments = Vec::new();

    for culled in [PICTURE, PICTURE_FADING] {
      for draw in self.draws.get(culled).map_or(&[][..], Vec::as_slice) {
        let level = self.level_of(draw.model, draw.level);

        for sheets in [false, true] {
          let range = level.map_or(0..0, |level| {
            if sheets {
              level.sheets.clone()
            } else {
              level.solid.clone()
            }
          });

          arguments.push([range.end - range.start, 0, range.start, 0, 0]);
        }
      }
    }

    self.occlusion.prepare(
      gpu,
      &self.culled,
      &arguments,
      &self.instances,
      self.capacity,
      view.seen_from,
      [view.camera[0], view.camera[1]],
      view.map_meters,
    );

    for (view, draws) in self.draws.iter().enumerate() {
      for draw in draws {
        let Some(level) = self.level_of(draw.model, draw.level) else {
          continue;
        };
        let calls = u32::from(!level.solid.is_empty()) + u32::from(!level.sheets.is_empty());

        report.draw_calls += calls;

        if view == PICTURE || view == PICTURE_FADING {
          let triangles = level.triangles() * u64::from(draw.count);
          let at = usize::from(draw.level);

          report.things_drawn += draw.count;
          report.triangles_drawn += triangles;

          if let Some(sum) = report.thing_triangles_by_level.get_mut(at) {
            *sum += triangles;
          }

          if let Some(sum) = report.things_by_level.get_mut(at) {
            *sum += draw.count;
          }
        } else {
          report.shadow_things_drawn += draw.count;
          report.shadow_triangles_drawn += level.triangles() * u64::from(draw.count);
        }
      }
    }
  }
}
