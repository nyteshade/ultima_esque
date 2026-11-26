//! The name of the builder that made an item.

use super::made::Made;

impl Made {
  /// The builder's name, as the JavaScript file is called.
  pub fn kind(&self) -> &'static str {
    match self {
      Self::Altar { .. } => "altar",
      Self::Banner { .. } => "banner",
      Self::Barrel { .. } => "barrel",
      Self::Bed { .. } => "bed",
      Self::Bench { .. } => "bench",
      Self::Bones { .. } => "bones",
      Self::Boulder { .. } => "boulder",
      Self::Brazier { .. } => "brazier",
      Self::Building { .. } => "building",
      Self::Candle { .. } => "candle",
      Self::Cart { .. } => "cart",
      Self::Cat { .. } => "cat",
      Self::Chest { .. } => "chest",
      Self::Counter { .. } => "counter",
      Self::Crate { .. } => "crate",
      Self::Fence { .. } => "fence",
      Self::Fountain { .. } => "fountain",
      Self::Haystack { .. } => "haystack",
      Self::Hearth { .. } => "hearth",
      Self::Hedge { .. } => "hedge",
      Self::Lamp { .. } => "lamp",
      Self::Mushrooms { .. } => "mushrooms",
      Self::Paving { .. } => "paving",
      Self::Pillar { .. } => "pillar",
      Self::Plot { .. } => "plot",
      Self::Rack { .. } => "rack",
      Self::Rug { .. } => "rug",
      Self::Sconce { .. } => "sconce",
      Self::Seat { .. } => "seat",
      Self::Shelves { .. } => "shelves",
      Self::Stalagmite { .. } => "stalagmite",
      Self::Stall { .. } => "stall",
      Self::Statue { .. } => "statue",
      Self::Stool { .. } => "stool",
      Self::Table { .. } => "table",
      Self::Tableware { .. } => "tableware",
      Self::Throne { .. } => "throne",
      Self::Tomb { .. } => "tomb",
      Self::Tree { .. } => "tree",
      Self::Washing { .. } => "washing",
      Self::Well { .. } => "well",
      Self::Woodpile { .. } => "woodpile",
      Self::Person(_) => "person",
    }
  }
}
