//! The rooms a building is divided into.

/// What a room is for, which decides how it is furnished.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoomUse {
  /// The one living room of a cottage: hearth, table, bed.
  Living,
  /// A bedchamber.
  Bedroom,
  /// The public room of an inn: counter, barrels, tables.
  TapRoom,
  /// A town's common hall: hearth, long tables.
  CommonHall,
  /// Soldiers' quarters: cots, racks, a brazier.
  Dormitory,
  /// A shop's front room: counter and shelves.
  Shop,
  /// A store room: barrels, crates, sacks.
  Store,
  /// A chapel: altar inside a ring of pillars.
  Sanctum,
  /// A lord's hall: dais, long tables, pillars.
  GreatHall,
  /// A throne hall: an avenue of pillars to the throne.
  ThroneHall,
  /// The grinding floor of a windmill.
  MillRoom,
  /// A floor of a tower with nothing but the stair and what is stored beside it.
  TowerFloor,
  /// The lamp room at the top of a lighthouse.
  LampRoom,
  /// A stable: stalls and hay.
  Stable,
  /// A guard room in a gatehouse or a keep.
  GuardRoom,
}

/// One room: a rectangle of floor on one storey.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
  /// Which storey it is on, 0 being the ground floor.
  pub storey: usize,
  /// Its west edge (least x), in metres in the building.
  pub west: f64,
  /// Its east edge.
  pub east: f64,
  /// Its north edge (least z).
  pub north: f64,
  /// Its south edge.
  pub south: f64,
  /// What it is for.
  pub purpose: RoomUse,
}

impl Room {
  /// Its size along x, in metres.
  #[must_use]
  pub fn width(&self) -> f64 {
    self.east - self.west
  }

  /// Its size along z, in metres.
  #[must_use]
  pub fn depth(&self) -> f64 {
    self.south - self.north
  }

  /// Its middle, as (x, z).
  #[must_use]
  pub fn middle(&self) -> (f64, f64) {
    (
      (self.west + self.east) / 2.0,
      (self.north + self.south) / 2.0,
    )
  }

  /// True when the point (`x`, `z`) is inside the room.
  #[must_use]
  pub fn holds(&self, x: f64, z: f64) -> bool {
    x > self.west && x < self.east && z > self.north && z < self.south
  }
}
