//! What a terrain's ground is made of.

/// What the ground of a terrain is made of. Mirrors the numbers of `SURFACES` in
/// ground-color.js: 0 grass, 1 rock, 2 sand, 3 soil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroundMade {
  /// Grass: whatever is not one of the others.
  Grass,
  /// Bare rock: mountains and lava.
  Rock,
  /// Sand: desert, the beds of the waters, bridges and snow.
  Sand,
  /// Soil: forest floors, roads, fields, marsh and tundra.
  Soil,
}

impl GroundMade {
  /// What the ground of the terrain with this catalog ID is made of. Same table as
  /// `SURFACES` in ground-color.js; an ID it does not list is grass.
  #[must_use]
  pub fn of_terrain(id: &str) -> Self {
    match id {
      "mountains" | "lava" => Self::Rock,
      "desert" | "shallows" | "water" | "deep_water" | "bridge" | "river" | "snow" => Self::Sand,
      "forest" | "taiga" | "jungle" | "road" | "farmland" | "swamp" | "tundra" => Self::Soil,
      _ => Self::Grass,
    }
  }

  /// The number ground-color.js writes for this: 0 grass, 1 rock, 2 sand, 3 soil.
  #[must_use]
  pub fn number(self) -> u32 {
    match self {
      Self::Grass => 0,
      Self::Rock => 1,
      Self::Sand => 2,
      Self::Soil => 3,
    }
  }

  /// Where this kind's share is kept in [`crate::GroundCover::surface`]:
  /// rock 0, sand 1, soil 2. Grass has no place of its own; it is whatever is left over.
  pub(super) fn slot(self) -> Option<usize> {
    match self {
      Self::Grass => None,
      Self::Rock => Some(0),
      Self::Sand => Some(1),
      Self::Soil => Some(2),
    }
  }
}
