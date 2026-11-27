//! Stairs between storeys.

use super::wall_side::WallSide;

/// The rise of one step, in metres. 0.19 is a comfortable domestic riser (building
/// codes cap it near 0.2); old cottage stairs were steeper.
pub const STEP_RISE: f64 = 0.19;

/// The going of one step, in metres: 0.25, which with a 0.19 rise meets the old rule
/// that twice the rise plus the going is about 0.63 (one pace).
pub const STEP_GOING: f64 = 0.25;

/// How wide a stair is, in metres: 1.0, so that a walker 0.84 m across (the avatar's
/// collision radius twice) climbs it with a hand's breadth to spare on each side.
pub const STAIR_WIDTH: f64 = 1.0;

/// A stair from one storey up to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stair {
  /// A straight flight against a wall.
  Straight {
    /// The storey it climbs from.
    from_storey: usize,
    /// The middle of its bottom step: x in the building, in metres.
    foot_x: f64,
    /// The middle of its bottom step: z in the building.
    foot_z: f64,
    /// The way it climbs: toward this wall.
    toward: WallSide,
  },
  /// A steep ladder stair to a loft, where there is no room for a flight: it climbs a
  /// storey in [`LADDER_GOING`] and comes up through a small trap in the floor above.
  Ladder {
    /// The storey it climbs from.
    from_storey: usize,
    /// The middle of its foot: x in the building, in metres.
    foot_x: f64,
    /// The middle of its foot: z in the building.
    foot_z: f64,
    /// The way it climbs: toward this wall.
    toward: WallSide,
  },
  /// A stair of stone treads winding up the inside of a round tower's wall, a storey per turn or
  /// less, through every floor.
  Spiral {
    /// Angle where it leaves the lowest floor, in radians (0 at the front, growing
    /// toward the east).
    start: f64,
  },
}

/// How far a ladder stair runs along the floor from its foot to its head, in metres. A
/// loft ladder (a "companion" or miller's ladder) stands at 65 to 75 degrees: a 2.5 m
/// storey climbed in 1.0 m is 68 degrees.
pub const LADDER_GOING: f64 = 1.0;

/// The rise from one tread of a ladder stair to the next, in metres: 0.25, a rung's
/// spacing, where a stair's riser is 0.19.
pub const LADDER_RISE: f64 = 0.25;

/// A flight that runs straight along the floor, whether a stair or a ladder: where it
/// starts, which way it climbs and how far it runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Flight {
  /// The storey it climbs from.
  pub(super) from_storey: usize,
  /// The middle of its foot: x in the building, in metres.
  pub(super) foot_x: f64,
  /// The middle of its foot: z in the building.
  pub(super) foot_z: f64,
  /// The wall it climbs toward.
  pub(super) toward: WallSide,
  /// How far it runs along the floor, in metres.
  pub(super) run: f64,
  /// True for a ladder.
  pub(super) ladder: bool,
}
