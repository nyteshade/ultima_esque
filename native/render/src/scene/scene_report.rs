//! What preparing one frame did.

/// What [`crate::Scene::prepare`] did for one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SceneReport {
  /// Terrain chunks whose finished meshes were uploaded this frame.
  pub chunks_built: u32,
  /// Terrain chunks that will be drawn: built, within the view distance and inside the view.
  pub chunks_drawn: u32,
  /// Terrain chunks within the view distance that are still being built, and so are not
  /// drawn yet.
  pub chunks_waiting: u32,
  /// Built terrain chunks that were let go this frame, to keep within the budget.
  pub chunks_let_go: u32,
  /// Triangles the picture is drawn from: the ground's chunks in view, everything that
  /// stands on it, the avatar, and the water's surface with its rings and bubbles. What the shadow maps draw is not in it.
  pub triangles_drawn: u64,
  /// Terrain chunks drawn into the shadow maps, all four added up. A chunk that casts into
  /// two maps counts twice.
  pub shadow_chunks_drawn: u32,
  /// Copies of models drawn into the picture: trees, rocks, buildings. A thing changing
  /// its level of detail counts twice while both levels show.
  pub things_drawn: u32,
  /// Copies of models drawn into the shadow maps, all four added up.
  pub shadow_things_drawn: u32,
  /// Triangles the shadow maps draw of those copies. The ground's are not in it.
  pub shadow_triangles_drawn: u64,
  /// Cells of ground cover whose finished clumps were uploaded this frame.
  pub grass_cells_built: u32,
  /// Clumps of grass, stands of flowers and tufts of crop drawn into the picture.
  pub grass_clumps_drawn: u32,
  /// Triangles those clumps are drawn from. They are in `triangles_drawn` too.
  pub grass_triangles_drawn: u64,
  /// Drops of rain, flakes of snow and puffs of chimney smoke drawn, each a card of two
  /// triangles. They are not in `triangles_drawn`.
  pub weather_drawn: u32,
  /// Draw calls the frame makes for the ground's chunks, the copies of models and the cells
  /// of ground cover, into
  /// the picture and the shadow maps together. The handful the avatar, the sky, the water
  /// and the last steps make each frame are the same every frame and are not in it.
  pub draw_calls: u32,
}
