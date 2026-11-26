//! The kinds of dungeon.

/// A kind of dungeon. Mirrors the keys of `STYLES` in
/// `renderer/interiors/dungeon/level-plan.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DungeonStyle {
  /// Natural caverns of rough rock, which a `cave` landmark leads down into.
  Cave,
  /// Built vaults of masonry, under a `ruins` landmark.
  Crypt,
}

impl DungeonStyle {
  /// The style's name as the JavaScript spells it.
  pub fn id(self) -> &'static str {
    match self {
      Self::Cave => "cave",
      Self::Crypt => "crypt",
    }
  }

  /// The style with a name, or `None` for a name that is no style of dungeon.
  pub fn named(name: &str) -> Option<Self> {
    [Self::Cave, Self::Crypt]
      .into_iter()
      .find(|style| style.id() == name)
  }

  /// The style of dungeon a landmark model leads down into, or `None` for a model that
  /// is no way into one. Mirrors `DUNGEONS` in `renderer/interiors/place-key.js`.
  pub fn under(model: &str) -> Option<Self> {
    match model {
      "cave" => Some(Self::Cave),
      "ruins" => Some(Self::Crypt),
      _ => None,
    }
  }
}
