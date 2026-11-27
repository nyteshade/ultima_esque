//! The kinds of building there are plans for.

/// What a building is. Each kind has a function that draws up its plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BuildingKind {
  /// A one-room house with a loft: the home of a village family.
  Cottage,
  /// A two-storey house on a town street.
  TownHouse,
  /// An inn: a tap room below and chambers above.
  Inn,
  /// A town's common hall.
  CommonHall,
  /// Soldiers' quarters.
  Barracks,
  /// A shop with its store behind.
  Shop,
  /// A chapel.
  Chapel,
  /// A lord's great hall.
  GreatHall,
  /// A throne hall.
  ThroneHall,
  /// A stable.
  Stable,
  /// A timber shed on a quay or in a yard.
  Shed,
  /// The square stone tower at the heart of a keep.
  KeepTower,
  /// A round tower on a curtain wall.
  WallTower,
  /// A gatehouse with a passage through it.
  Gatehouse,
  /// A tower windmill.
  Windmill,
  /// A lighthouse.
  Lighthouse,
  /// A narrow town house built wall to wall with its neighbours in a row.
  RowHouse,
  /// A threshing barn.
  Barn,
  /// A blacksmith's workshop.
  Smithy,
  /// A two-storey granary and store.
  Storehouse,
}

impl BuildingKind {
  /// Every kind.
  pub const ALL: [Self; 20] = [
    Self::Cottage,
    Self::TownHouse,
    Self::Inn,
    Self::CommonHall,
    Self::Barracks,
    Self::Shop,
    Self::Chapel,
    Self::GreatHall,
    Self::ThroneHall,
    Self::Stable,
    Self::Shed,
    Self::KeepTower,
    Self::WallTower,
    Self::Gatehouse,
    Self::Windmill,
    Self::Lighthouse,
    Self::RowHouse,
    Self::Barn,
    Self::Smithy,
    Self::Storehouse,
  ];

  /// A plain name for the kind, for lists and file names.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Cottage => "cottage",
      Self::TownHouse => "town-house",
      Self::Inn => "inn",
      Self::CommonHall => "common-hall",
      Self::Barracks => "barracks",
      Self::Shop => "shop",
      Self::Chapel => "chapel",
      Self::GreatHall => "great-hall",
      Self::ThroneHall => "throne-hall",
      Self::Stable => "stable",
      Self::Shed => "shed",
      Self::KeepTower => "keep-tower",
      Self::WallTower => "wall-tower",
      Self::Gatehouse => "gatehouse",
      Self::Windmill => "windmill",
      Self::Lighthouse => "lighthouse",
      Self::RowHouse => "row-house",
      Self::Barn => "barn",
      Self::Smithy => "smithy",
      Self::Storehouse => "storehouse",
    }
  }
}
