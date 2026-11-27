//! The game's sound: who listens and what they hear, played through the audio device in
//! the window or written to a file with `--render-sound`.
//!
//! - `game_sound.rs`: [`GameSound`], the window's sound, frame by frame, with
//!   [`SOUND_SEED`].
//! - `hearer.rs`: [`Hearer`], who is listening, and the scene the rules make of it.
//! - `render_sound.rs`: [`render_sound`], `--render-sound`.
//! - `sound_report.rs`: [`SoundReport`], what a rendered sound held.
//! - `inside_building.rs`: [`inside_building`], `--inside`.

mod game_sound;
mod hearer;
mod inside_building;
mod render_sound;
mod sound_report;

pub use game_sound::{GameSound, SOUND_SEED};
pub use hearer::Hearer;
pub use inside_building::inside_building;
pub use render_sound::render_sound;
pub use sound_report::SoundReport;
