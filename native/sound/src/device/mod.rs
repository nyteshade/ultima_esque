//! The audio device: the only part of the crate that names cpal.
//!
//! - `speaker.rs`: [`Speaker`], the default output device playing the mixer.
//! - `silence.rs`: [`Silence`], why there is no sound, which is not an error.
//! - `stream_health.rs`: [`StreamHealth`] and [`HealthReport`], how the audio thread is
//!   keeping up.
//! - `write_frames.rs`: [`write_frames`] and [`SCRATCH_FRAMES`], one buffer of the
//!   device's own samples.

mod silence;
mod speaker;
mod stream_health;
mod write_frames;

pub use silence::Silence;
pub use speaker::Speaker;
pub use stream_health::{HealthReport, StreamHealth};
pub use write_frames::{SCRATCH_FRAMES, write_frames};
