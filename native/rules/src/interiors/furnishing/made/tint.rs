//! The colour a plan chooses for an item.

use super::made::Made;

impl Made {
  /// The one colour the plan chooses for the item, as `#rrggbb`, where its builder takes
  /// one: a bed's blanket, a stall's awning, a banner's cloth. `None` for an item built
  /// in its own colours, and for a building, whose colours are its `look`.
  pub fn tint(&self) -> Option<&'static str> {
    match self {
      Self::Altar { glow, .. } | Self::Mushrooms { glow, .. } => Some(glow),
      Self::Banner { color, .. }
      | Self::Rug { color, .. }
      | Self::Throne { color, .. }
      | Self::Paving { color, .. } => Some(color),
      Self::Bed { blanket, .. } => Some(blanket),
      Self::Cat { fur, .. } => Some(fur),
      Self::Stall { awning, .. } => Some(awning),
      _ => None,
    }
  }
}
