//! The generated soundscape: wind, rain, surf, thunder, footsteps, birds and the dawn
//! chorus, crickets, frogs and fire, made from the audio rules (`rules::audio`) with no
//! recorded sound. Depends on `rules` and `world`, never on a window or the GPU.
//!
//! Two layers. Nearly everything is plain arithmetic on samples, testable with no audio
//! device: `synth/` (what Web Audio gave the browser for free) and `mixer/` (what the
//! browser's audio context did with it), driven by [`Soundscape`]. Only `device/` names
//! cpal: it opens the default output and runs the mixer on its audio thread.
//!
//! - `soundscape.rs`: [`Soundscape`], what plays frame by frame, as [`Command`]s.
//! - `mixer/`: [`Mixer`] and [`Command`], the whole soundscape mixed sample by sample, with
//!   its [`NoiseLayer`]s and the [`Voice`]s ([`ToneVoice`], [`NoiseVoice`]) of its
//!   [`VoicePool`] of [`POOL_SIZE`].
//! - `synth/`: [`Oscillator`], [`NoiseLoop`], [`NoiseReader`] with [`Reach`],
//!   [`BiquadCoefficients`], [`Biquad`] with [`RETUNE_EVERY`], [`Timeline`] with
//!   [`Approach`] and [`MOST_POINTS`], [`Eased`], [`stereo_pan`], and [`soft_clip`] with
//!   [`CLIP_KNEE`].
//! - `device/`: [`Speaker`], [`Silence`], [`StreamHealth`] with [`HealthReport`], and
//!   [`write_frames`] with [`SCRATCH_FRAMES`].
//! - `meter/`: [`Measurement`], [`loudness_track`], [`power_spectrum`], [`BAND_TOPS`],
//!   [`BAND_NAMES`] and [`SPECTRUM_SAMPLES`]: sound measured.
//! - `wav/`: [`write_wav`] and [`sixteen_bits`]: sound written to a file.
//! - `sound_error.rs`: [`SoundError`], every way writing sound can fail.

mod device;
mod meter;
mod mixer;
mod sound_error;
mod soundscape;
mod synth;
mod wav;

pub use device::{HealthReport, SCRATCH_FRAMES, Silence, Speaker, StreamHealth, write_frames};
pub use meter::{
  BAND_NAMES, BAND_TOPS, Measurement, SPECTRUM_SAMPLES, loudness_track, power_spectrum,
};
pub use mixer::{Command, Mixer, NoiseLayer, NoiseVoice, POOL_SIZE, ToneVoice, Voice, VoicePool};
pub use sound_error::SoundError;
pub use soundscape::Soundscape;
pub use synth::{
  Approach, Biquad, BiquadCoefficients, CLIP_KNEE, Eased, MOST_POINTS, NoiseLoop, NoiseReader,
  Oscillator, RETUNE_EVERY, Reach, Timeline, soft_clip, stereo_pan,
};
pub use wav::{sixteen_bits, write_wav};
