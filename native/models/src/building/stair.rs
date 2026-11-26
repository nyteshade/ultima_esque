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
  /// A stair of stone treads winding up the inside of a round tower's wall, a storey per turn or
  /// less, through every floor.
  Spiral {
    /// Angle where it leaves the lowest floor, in radians (0 at the front, growing
    /// toward the east).
    start: f64,
  },
}
