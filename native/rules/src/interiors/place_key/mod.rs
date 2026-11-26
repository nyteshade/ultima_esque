//! Which place a landmark or a door leads into, and how that is written down. Mirrors
//! `renderer/interiors/place-key.js`.

mod dungeon_style;
mod entry_for;
mod place_key;
mod place_kind;

pub use dungeon_style::DungeonStyle;
pub use entry_for::entry_for;
pub use place_key::PlaceKey;
pub use place_kind::PlaceKind;
