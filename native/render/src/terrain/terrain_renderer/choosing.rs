//! Which chunks each view draws, and drawing them.

use super::terrain_renderer::TerrainRenderer;
use crate::camera::Frustum;
use crate::detail::{DetailChooser, ViewScale};
use crate::scene::SceneReport;
use crate::shadow::{CASCADE_COUNT, ShadowCascade};
use crate::water::SeaGroup;

/// Indices that draw one triangle.
const INDICES_PER_TRIANGLE: u32 = 3;

/// The furthest a far chunk's coarser triangles may be from its finest on screen, in
/// pixels: half a pixel. A point of the ground moved by less than that stays in the pixel
/// it was drawn in or moves to the next by less than half its width, which the four
/// samples a pixel then blend, so that a chunk changing level changes no outline by a
/// whole pixel. The distance each chunk changes at follows from this, from how rough that
/// chunk is (`detail_error`), and from the picture's height and field of view.
const ALLOWED_ERROR_PIXELS: f64 = 0.5;

/// How far the nearest point of a box is from a camera `camera_height` meters up at the
/// origin, in meters. `low` and `high` are the box's corners as east, up and south.
fn distance_to_box(camera_height: f64, low: [f64; 3], high: [f64; 3]) -> f64 {
  let outside = |at: f64, low: f64, high: f64| (low - at).max(at - high).max(0.0);
  let east = outside(0.0, low[0], high[0]);
  let up = outside(camera_height, low[1], high[1]);
  let south = outside(0.0, low[2], high[2]);

  (east * east + up * up + south * south).sqrt()
}

impl TerrainRenderer {
  /// Of the chunks [`TerrainRenderer::take_in`] placed, chooses those the camera sees
  /// (`frustum`) and, for each shadow map, those that may cast into it (`cascades`), and
  /// fills in `report` with how many of each there are.
  ///
  /// Each chunk the camera sees is given the coarsest level of detail whose error stays
  /// within [`ALLOWED_ERROR_PIXELS`] in a picture of `scale`, seen from `camera_height`
  /// meters above sea level. The shadow maps are always drawn from the finest level, so a
  /// shadow's outline does not change with the level of the ground it falls on.
  pub(crate) fn choose(
    &mut self,
    frustum: &Frustum,
    cascades: &[ShadowCascade; CASCADE_COUNT],
    scale: &ViewScale,
    camera_height: f64,
    report: &mut SceneReport,
  ) {
    let side_meters = f64::from(self.grid.chunk_tiles()) * self.grid.tile_meters();
    let chooser = DetailChooser::new(ALLOWED_ERROR_PIXELS);
    let mut triangles = 0_u64;

    self.in_picture.clear();
    self.in_picture_levels.clear();

    for casting in &mut self.casting {
      casting.clear();
    }

    // At most one entry per chunk of the map, and a map has far fewer than 2^32 chunks.
    for (place, chunk) in (0_u32..).zip(&self.placed) {
      let (low, high) = chunk.corners(side_meters);

      if frustum.intersects_box(low, high) {
        let errors = self
          .chunks
          .get(chunk.position)
          .map_or(&[][..], |buffers| &buffers.detail_errors_meters[..]);
        let before = self.level_of.get(chunk.position).copied().map(usize::from);
        let level = chooser.by_error(
          errors,
          distance_to_box(camera_height, low, high),
          scale,
          before,
        );
        // There are at most three coarser levels.
        let level = u8::try_from(level).unwrap_or(0);

        if let Some(kept) = self.level_of.get_mut(chunk.position) {
          *kept = level;
        }

        triangles += u64::from(self.index_count_of(level) / INDICES_PER_TRIANGLE);
        self.in_picture.push(place);
        self.in_picture_levels.push(level);
      }

      for (casting, cascade) in self.casting.iter_mut().zip(cascades) {
        if cascade.may_hold_box(low, high) {
          casting.push(place);
        }
      }
    }

    let whole = u32::try_from(self.placed.len()).unwrap_or(u32::MAX);

    self.horizon_in_picture.clear();

    for (place, chunk) in (whole..).zip(&self.horizon_placed) {
      let (low, high) = chunk.corners(side_meters);

      if frustum.intersects_box(low, high) {
        self.horizon_in_picture.push(place);
      }
    }

    let count = |chunks: usize| u32::try_from(chunks).unwrap_or(u32::MAX);

    triangles += u64::from(self.horizon.index_count / INDICES_PER_TRIANGLE)
      * self.horizon_in_picture.len() as u64;
    report.horizon_chunks_drawn = count(self.horizon_in_picture.len());
    report.draw_calls += report.horizon_chunks_drawn;
    report.chunks_drawn = count(self.in_picture.len());
    report.shadow_chunks_drawn = count(self.casting.iter().map(Vec::len).sum());
    report.triangles_drawn += triangles;
    report.draw_calls += report.chunks_drawn + report.shadow_chunks_drawn;
  }

  /// How many indices the triangle list of `level` holds: 0 is the finest.
  fn index_count_of(&self, level: u8) -> u32 {
    usize::from(level)
      .checked_sub(1)
      .and_then(|coarser| self.coarser.get(coarser))
      .map_or(self.index_count, |(_list, count)| *count)
  }

  /// Draws the chunks at `places` of the placed list into `pass` with whichever pipeline is
  /// already set, each with the level of detail beside it in `levels`, or all with the
  /// finest when there are none.
  fn draw_placed(&self, pass: &mut wgpu::RenderPass<'_>, places: &[u32], levels: &[u8]) {
    let mut bound = None;

    pass.set_vertex_buffer(1, self.offsets.slice(..));

    for (at, place) in places.iter().enumerate() {
      let buffers = usize::try_from(*place)
        .ok()
        .and_then(|place| self.placed.get(place))
        .and_then(|chunk| self.chunks.get(chunk.position));
      let level = levels.get(at).copied().unwrap_or(0);

      if bound != Some(level) {
        // `slice(..)` of a whole buffer cannot be out of bounds, and no list is empty: a
        // `ChunkGrid` has at least one chunk of at least one quad.
        let list = usize::from(level)
          .checked_sub(1)
          .and_then(|coarser| self.coarser.get(coarser))
          .map_or(&self.index, |(list, _count)| list);

        pass.set_index_buffer(list.slice(..), wgpu::IndexFormat::Uint16);
        bound = Some(level);
      }

      if let Some(buffers) = buffers {
        pass.set_vertex_buffer(0, buffers.vertices.slice(..));
        pass.draw_indexed(0..self.index_count_of(level), 0, *place..*place + 1);
      }
    }
  }

  /// Draws the chunks the camera sees into `pass`, which must already have the frame's
  /// group bound as group 0. `sea` is what the shore is drawn by.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, sea: &SeaGroup) {
    if self.in_picture.is_empty() && self.horizon_in_picture.is_empty() {
      return;
    }

    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(1, &sea.bind_group, &[]);
    pass.set_bind_group(2, &self.grain.bind_group, &[]);
    self.draw_placed(pass, &self.in_picture, &self.in_picture_levels);
    self.draw_horizon(pass);
  }

  /// Draws the chunks of the horizon the camera sees into `pass`, after the whole chunks so
  /// that the nearer ground is already in the depth buffer. Each is its part of the one
  /// horizon buffer, found by its first vertex.
  fn draw_horizon(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.horizon_in_picture.is_empty() {
      return;
    }

    pass.set_vertex_buffer(0, self.horizon.vertices.slice(..));
    pass.set_vertex_buffer(1, self.offsets.slice(..));
    pass.set_index_buffer(self.horizon.index.slice(..), wgpu::IndexFormat::Uint16);

    let whole = self.placed.len();

    for place in &self.horizon_in_picture {
      let chunk = usize::try_from(*place)
        .ok()
        .and_then(|place| place.checked_sub(whole))
        .and_then(|at| self.horizon_placed.get(at));

      if let Some(base) = chunk.and_then(|chunk| self.horizon.base_vertex(chunk.position)) {
        pass.draw_indexed(0..self.horizon.index_count, base, *place..*place + 1);
      }
    }
  }

  /// Draws the chunks that may cast into shadow map `cascade` into `pass`, which must be
  /// that map's own pass (`ShadowMaps::begin_pass`).
  pub(crate) fn draw_casters(&self, pass: &mut wgpu::RenderPass<'_>, cascade: usize) {
    let Some(casting) = self.casting.get(cascade).filter(|list| !list.is_empty()) else {
      return;
    };

    pass.set_pipeline(&self.shadow_pipeline);
    self.draw_placed(pass, casting, &[]);
  }
}
