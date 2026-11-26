//! What can be wrong with a building plan.

/// One way a plan cannot be built or cannot be used. Each names the offender by its
/// place in the plan's list.
#[derive(Debug, Clone, PartialEq)]
pub enum PlanFault {
  /// An opening names a wall the building does not have.
  NoSuchWall {
    /// The opening's place in the plan.
    opening: usize,
  },
  /// An opening runs past the end of its wall, or closer to it than a pier of masonry.
  PastWallEnd {
    /// The opening's place in the plan.
    opening: usize,
  },
  /// An opening's head is higher than its storey has wall for.
  TooTall {
    /// The opening's place in the plan.
    opening: usize,
  },
  /// Two openings in one wall overlap, or leave less than a pier between them.
  Overlap {
    /// The first opening's place in the plan.
    first: usize,
    /// The second's.
    second: usize,
  },
  /// A doorway is not the size its door needs.
  DoorDoesNotFit {
    /// The opening's place in the plan.
    opening: usize,
  },
  /// A room reaches outside the walls.
  RoomOutside {
    /// The room's place in the plan.
    room: usize,
  },
  /// A piece of furniture stands in a wall, in a stair or in another piece.
  FurnitureCollides {
    /// The piece's place in the plan.
    piece: usize,
  },
  /// The building has no outside door on the ground floor.
  NoEntrance,
  /// Something solid stands where a walker arrives, at a stair's foot or beside an
  /// inside door.
  WaypointBlocked {
    /// The storey.
    storey: usize,
    /// The place, as (x, z) in metres.
    at: (f64, f64),
  },
  /// Too little of a floor can be walked to from where a walker arrives on it.
  FloorCutOff {
    /// The storey.
    storey: usize,
    /// The share of its open floor that can be reached, 0–1.
    share: f64,
  },
}
