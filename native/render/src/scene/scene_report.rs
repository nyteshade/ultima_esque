//! What preparing one frame did.

use crate::things::THING_LEVELS;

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
  /// Built terrain chunks kept, in view or not.
  pub chunks_held: u32,
  /// Chunks drawn into the picture from the horizon: those beyond the whole chunks' reach
  /// that the haze leaves in sight, and those within it still being built.
  pub horizon_chunks_drawn: u32,
  /// Bytes the ground holds on the GPU: the whole chunks kept and the horizon.
  pub ground_bytes: u64,
  /// Models of things held on the GPU, every level of each.
  pub models_held: u32,
  /// Bytes those models take on the GPU.
  pub model_bytes: u64,
  /// Models of things uploaded this frame: those named by chunks newly built, a few
  /// megabytes a frame (`MODEL_BYTES_PER_FRAME`).
  pub models_uploaded: u32,
  /// Their bytes.
  pub model_bytes_uploaded: u64,
  /// How long uploading them took on the frame's own thread, in microseconds.
  pub model_upload_microseconds: u64,
  /// Triangles the picture is drawn from: the ground's chunks in view, everything that
  /// stands on it, the avatar, and the water's surface with its rings and bubbles. What the shadow maps draw is not in it.
  pub triangles_drawn: u64,
  /// Terrain chunks drawn into the shadow maps, all four added up. A chunk that casts into
  /// two maps counts twice.
  pub shadow_chunks_drawn: u32,
  /// Copies of models drawn into the picture: trees, rocks, buildings. A thing changing
  /// its level of detail counts twice while both levels show.
  pub things_drawn: u32,
  /// Triangles of things in the picture, by the level of detail they were drawn at, 0 the
  /// finest: where a frame's triangles go.
  pub thing_triangles_by_level: [u64; THING_LEVELS],
  /// Copies of models in the picture, by the level they were drawn at.
  pub things_by_level: [u32; THING_LEVELS],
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
