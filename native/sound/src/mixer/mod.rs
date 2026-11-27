//! The mixer: what the browser's `AudioContext` did with the nodes the soundscape built in
//! it, as plain arithmetic on samples.
//!
//! - `command.rs`: [`Command`], what the game tells the mixer.
//! - `mixer.rs`: [`Mixer`], the whole soundscape mixed sample by sample.
//! - `noise_layer.rs`: [`NoiseLayer`], one continuous layer of filtered noise.
//! - `noise_voice.rs`: [`NoiseVoice`], a footstep, a crackle or a roll of thunder playing.
//! - `tone_voice.rs`: [`ToneVoice`], one tone of an animal's call playing.
//! - `voice.rs`: [`Voice`], either of those two.
//! - `voice_pool.rs`: [`VoicePool`] and [`POOL_SIZE`], the places sounds play in.

mod command;
mod mixer;
mod noise_layer;
mod noise_voice;
mod tone_voice;
mod voice;
mod voice_pool;

pub use command::Command;
pub use mixer::Mixer;
pub use noise_layer::NoiseLayer;
pub use noise_voice::NoiseVoice;
pub use tone_voice::ToneVoice;
pub use voice::Voice;
pub use voice_pool::{POOL_SIZE, VoicePool};
