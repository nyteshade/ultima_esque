//! The kinds of four-footed animal there are.

/// A kind of four-footed animal: the grazers of the open country (one for each ground of
/// `rules::wildlife::GRAZERS`), the sheep of the village yards and the traveller's mule.
/// Each is built at its own true size and shape; the herd rule's `size` then varies one
/// animal from the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Species {
  /// Wild cattle of the meadows: short curved horns, a deep chest. `grass` in `GRAZERS`.
  Cattle,
  /// Sheep of heath, downs and village yards: a fleece and a dark face. `scrub` and
  /// `hills` in `GRAZERS`, and the sheep of `YardFlock`.
  Sheep,
  /// Antelope of the savanna: light build, long legs, ringed horns swept back.
  /// `savanna` in `GRAZERS`.
  Antelope,
  /// The shaggy ox of the tundra: low, heavy, horns sweeping down and up. `tundra` in
  /// `GRAZERS`, whose look has horns and a dark coat.
  MuskOx,
  /// Red deer of the forest: a stag's branching antlers. `forest` in `GRAZERS`.
  RedDeer,
  /// The elk of the taiga: tall at the shoulder, broad flat antlers, a long face. `taiga`
  /// in `GRAZERS`.
  Elk,
  /// The camel of the desert: one hump, a long curved neck. `desert` in `GRAZERS`.
  Camel,
  /// A traveller's pack mule.
  Mule,
}

impl Species {
  /// Every species, in the order of their numbers.
  pub const ALL: [Self; 8] = [
    Self::Cattle,
    Self::Sheep,
    Self::Antelope,
    Self::MuskOx,
    Self::RedDeer,
    Self::Elk,
    Self::Camel,
    Self::Mule,
  ];

  /// The species that grazes the ground with this catalog ID, as `GRAZERS` names the
  /// grounds; `None` for ground that has no herds.
  #[must_use]
  pub fn of_ground(ground: &str) -> Option<Self> {
    match ground {
      "grass" => Some(Self::Cattle),
      "scrub" | "hills" => Some(Self::Sheep),
      "savanna" => Some(Self::Antelope),
      "tundra" => Some(Self::MuskOx),
      "forest" => Some(Self::RedDeer),
      "taiga" => Some(Self::Elk),
      "desert" => Some(Self::Camel),
      _ => None,
    }
  }

  /// A short name for the species, for the catalog.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Cattle => "cattle",
      Self::Sheep => "sheep",
      Self::Antelope => "antelope",
      Self::MuskOx => "musk-ox",
      Self::RedDeer => "red-deer",
      Self::Elk => "elk",
      Self::Camel => "camel",
      Self::Mule => "mule",
    }
  }
}
