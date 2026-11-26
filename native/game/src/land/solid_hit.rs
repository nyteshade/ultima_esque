//! What a walker ran into.

/// Something solid a walker's place is inside of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidHit {
  /// The shortest way out of it: how far east and how far south to go, in meters, to
  /// stand just clear.
  pub way_out: [f64; 2],
  /// Which thing of its chunk it is: a position in `ChunkThings::things`. `None` for
  /// ground the land has built (a floor's edge, a plinth, the side of a flight of steps).
  pub thing: Option<u32>,
  /// Whether its outline is round (a trunk, a boulder, a tower), which a walker goes
  /// round, and not straight-sided (a wall), which it stops at.
  pub round: bool,
}
