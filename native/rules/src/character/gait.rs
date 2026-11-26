//! What a figure carries from one frame to the next.

/// The three values `createCharacter` keeps between frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gait {
  /// How far through its stride the figure is, in radians: a full turn is one cycle of
  /// the legs. Grows without limit.
  pub(super) phase: f64,
  /// How long the figure has been alive, in seconds, by the frames' lengths added up,
  /// from a start that differs between figures so that no two sway, or kick, together.
  pub(super) idle: f64,
  /// How far the body leans forward, in radians.
  pub(super) lean: f64,
}

impl Gait {
  /// A figure at rest, upright, whose idle sway starts `idle_start` seconds in. The
  /// browser version draws that at random from 0 to 20 for each figure.
  #[must_use]
  pub fn starting(idle_start: f64) -> Self {
    Self {
      phase: 0.0,
      idle: idle_start,
      lean: 0.0,
    }
  }
}
