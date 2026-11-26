//! What a kind of dungeon is made of.

use crate::interiors::place_key::DungeonStyle;

/// What a kind of dungeon is made of. Mirrors an entry of `STYLES` in level-plan.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DungeonLook {
  /// What the HUD calls it.
  pub name: &'static str,
  /// Wall colour, `#rrggbb`.
  pub wall: &'static str,
  /// Floor colour, `#rrggbb`.
  pub floor: &'static str,
  /// True for built walls of coursed stone and a flagged floor; false for rough rock.
  pub masonry: bool,
}

impl DungeonLook {
  /// What a style of dungeon is made of.
  pub fn of(style: DungeonStyle) -> Self {
    match style {
      DungeonStyle::Cave => Self {
        name: "cavern",
        wall: "#5c5750",
        floor: "#46423c",
        masonry: false,
      },
      DungeonStyle::Crypt => Self {
        name: "crypt",
        wall: "#8f8a80",
        floor: "#5f5a53",
        masonry: true,
      },
    }
  }
}
