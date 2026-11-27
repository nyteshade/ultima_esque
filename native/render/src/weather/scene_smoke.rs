//! What a frame shows of the smoke from chimneys and from hearths.

/// One puff of smoke (`rules::interiors::smoke_puffs::puff_at`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmokePuff {
  /// Its middle, in meters east, up and south. Need not be wrapped onto the map: it is
  /// drawn at its copy nearest the camera.
  pub at: [f64; 3],
  /// How far across it is, in meters.
  pub size: f64,
}

/// The smoke of one frame: the chimneys' out of doors and the hearths' inside rooms, drawn
/// alike and as thick as the hour's fires make them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneSmoke<'frame> {
  /// Every puff in the air above a chimney.
  pub puffs: &'frame [SmokePuff],
  /// Every puff in the air above a hearth.
  pub hearths: &'frame [SmokePuff],
  /// How solid a puff looks, 0–1 (`rules::interiors::smoke_puffs::smoke_opacity`).
  pub opacity: f64,
}

impl SceneSmoke<'_> {
  /// No smoke.
  pub const NONE: SceneSmoke<'static> = SceneSmoke {
    puffs: &[],
    hearths: &[],
    opacity: 0.0,
  };
}
