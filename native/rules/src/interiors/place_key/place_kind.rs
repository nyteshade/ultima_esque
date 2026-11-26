//! The kinds of place that are planned, not generated.

/// A kind of planned place: the landmark models that open into one, and the buildings
/// inside them. Mirrors `PLANNED` in `renderer/interiors/place-key.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlaceKind {
  /// A walled town.
  Town,
  /// A village round a green.
  Village,
  /// A keep's bailey.
  Keep,
  /// The citadel's great court.
  Citadel,
  /// A town's common hall.
  Hall,
  /// An inn's taproom.
  Inn,
  /// A barracks.
  Barracks,
  /// A cottage.
  Cottage,
  /// A shrine's sanctum, or a chapel.
  Sanctum,
  /// A keep's great hall.
  GreatHall,
  /// The citadel's throne hall.
  ThroneHall,
}

impl PlaceKind {
  /// Every kind, in the order place-key.js lists them.
  pub const ALL: [Self; 11] = [
    Self::Town,
    Self::Village,
    Self::Keep,
    Self::Citadel,
    Self::Hall,
    Self::Inn,
    Self::Barracks,
    Self::Cottage,
    Self::Sanctum,
    Self::GreatHall,
    Self::ThroneHall,
  ];

  /// The kind's name as place-key.js spells it, which is also the landmark model that
  /// opens into it, where there is one.
  pub fn id(self) -> &'static str {
    match self {
      Self::Town => "town",
      Self::Village => "village",
      Self::Keep => "keep",
      Self::Citadel => "citadel",
      Self::Hall => "hall",
      Self::Inn => "inn",
      Self::Barracks => "barracks",
      Self::Cottage => "cottage",
      Self::Sanctum => "sanctum",
      Self::GreatHall => "great-hall",
      Self::ThroneHall => "throne-hall",
    }
  }

  /// The kind with a name, or `None` for a name that is no planned place.
  pub fn named(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|kind| kind.id() == name)
  }
}
