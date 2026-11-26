//! What a bystander is doing where they stand.

/// A bystander's work. Mirrors the `trade` of a `Bystander` in bystanders.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trade {
  /// Works a village's fields, in full day only.
  Farmhand,
  /// Fishes from the end of a pier.
  Angler,
  /// Stands outside a harbour town's lighthouse by day.
  Lightkeeper,
  /// Stands by a village's mill.
  Miller,
}

impl Trade {
  /// The trade's name as bystanders.js spells it, which is also the calling
  /// `interiors::small_talk` takes.
  pub fn id(self) -> &'static str {
    match self {
      Self::Farmhand => "farmhand",
      Self::Angler => "angler",
      Self::Lightkeeper => "lightkeeper",
      Self::Miller => "miller",
    }
  }
}
