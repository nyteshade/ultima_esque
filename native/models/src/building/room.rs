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
  /// A kitchen: cooking hearth, work table, pots.
  Kitchen,
  /// A garret or loft under the roof: pallets and stores.
  Garret,
  /// A barn: a threshing floor between bays of sheaves and hay.
  Barn,
  /// A smith's work bay: forge, anvil, quench trough.
  Forge,
  /// A grain floor: bins and sacks.
  Granary,
  /// A passage, a landing or a stair hall: kept clear to walk through.
  Corridor,
  /// The best chamber of a house: a householder's, an innkeeper's, a lord's.
  Chamber,
  /// A craftsman's workroom behind his shop.
  Workroom,
  /// A buttery: casks of ale and wine, and the cups.
  Buttery,
  /// A pantry: bread, and the dry stores of a kitchen.
  Pantry,
  /// The nave of a chapel: pews, the font by the door.
  Nave,
  /// A vestry or sacristy beside a chancel.
  Vestry,
  /// A room inside the door of a great building, where guards stand and visitors wait.
  Antechamber,
  /// A loft of hay over a stable.
  HayLoft,
  /// The chamber over a gate that its portcullis is wound up from.
  WindlassRoom,
}

impl RoomUse {
  /// The least and the greatest share of a room's floor that furniture stands on when
  /// the room is in use, 0–1. A furnished bedroom or kitchen has a quarter to a half of
  /// its floor under furniture (a bed alone is a fifth of a 9 m² chamber); a store is
  /// stacked fuller, and a tap room is all tables and benches; a hall keeps most of its floor for people, and a passage nearly all.
  #[must_use]
  pub fn furnished_share(self) -> (f64, f64) {
    match self {
      Self::Corridor => (0.0, 0.15),
      Self::ThroneHall | Self::LampRoom => (0.03, 0.2),
      Self::Sanctum | Self::Antechamber | Self::WindlassRoom | Self::TowerFloor => (0.05, 0.3),
      Self::GreatHall | Self::CommonHall | Self::Nave => (0.08, 0.3),
      Self::Garret | Self::MillRoom | Self::GuardRoom => (0.1, 0.4),
      Self::Forge | Self::Stable | Self::Barn => (0.12, 0.45),
      Self::Shop | Self::Workroom | Self::Living | Self::Kitchen => (0.14, 0.4),
      Self::TapRoom => (0.15, 0.45),
      Self::Bedroom | Self::Chamber | Self::Dormitory | Self::Vestry => (0.16, 0.5),
      Self::Store | Self::Buttery | Self::Pantry | Self::Granary | Self::HayLoft => (0.14, 0.55),
    }
  }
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
