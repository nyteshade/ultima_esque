//! What the figure is doing.

/// What a figure is doing, which decides how it holds itself. Same five as `Pose` in
/// character.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
  /// Standing, walking or running.
  Ground,
  /// In flight: leaning forward with its arms back.
  Flying,
  /// Afloat: lying forward and kicking.
  Swimming,
  /// Seated on a seat, with its thighs level and its shins hanging.
  Sitting,
  /// Seated on the ground itself, with its knees drawn up and its boots planted.
  SittingOnGround,
}

impl Stance {
  /// The stance character.js calls by this name, or `None` for a name it does not have.
  #[must_use]
  pub fn named(name: &str) -> Option<Self> {
    match name {
      "ground" => Some(Self::Ground),
      "flying" => Some(Self::Flying),
      "swimming" => Some(Self::Swimming),
      "sitting" => Some(Self::Sitting),
      "sitting-on-ground" => Some(Self::SittingOnGround),
      _ => None,
    }
  }
}
