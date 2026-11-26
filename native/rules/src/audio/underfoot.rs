//! What the ground sounds like underfoot.

/// A kind of ground by the sound a footstep makes on it. Same values as the `surface` of
/// a `Scene` in `renderer/audio/soundscape.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Underfoot {
  /// Turf and anything else soft and green.
  Grass,
  /// Bare earth: a road, a tilled field, a yard.
  Dirt,
  /// Loose sand.
  Sand,
  /// Snow, which creaks.
  Snow,
  /// Rock, or a flagged floor.
  Stone,
  /// Boards: a bridge, a floor.
  Wood,
  /// Water waded or swum through.
  Water,
}

impl Underfoot {
  /// Every kind of ground, in the order `STEPS` in `soundscape-events.js` lists them.
  pub const ALL: [Self; 7] = [
    Self::Grass,
    Self::Dirt,
    Self::Sand,
    Self::Snow,
    Self::Stone,
    Self::Wood,
    Self::Water,
  ];

  /// The name the JavaScript knows the ground by.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Grass => "grass",
      Self::Dirt => "dirt",
      Self::Sand => "sand",
      Self::Snow => "snow",
      Self::Stone => "stone",
      Self::Wood => "wood",
      Self::Water => "water",
    }
  }
}
