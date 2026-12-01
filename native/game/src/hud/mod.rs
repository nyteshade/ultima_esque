//! The text on screen: what the readout says, where and when, as the browser version's
//! page shows it. The words come from `rules::hud`; this joins them to the avatar, the
//! window and the picture, and `render::TextPanel` draws them.
//!
//! - `game_hud.rs`: [`GameHud`], the readout, the help line and the window's steadiness.
//! - `hud_facts.rs`: [`HudFacts`], what the readout is told about whoever is followed.
//! - `room_words.rs`: [`room_path`], [`room_word`] and [`building_words`], the words a
//!   building and its rooms are named by.
//! - `help_text.rs`: [`HELP_TEXT`], the keys and what they do.
//! - `picture_scale.rs`: [`PICTURE_SCALE`], the size of text in a picture with no window.

mod game_hud;
mod help_text;
mod hud_facts;
mod picture_scale;
mod room_words;
mod way_down;

pub use game_hud::GameHud;
pub use help_text::HELP_TEXT;
pub use hud_facts::HudFacts;
pub use picture_scale::PICTURE_SCALE;
pub use room_words::{building_words, room_path, room_word};
