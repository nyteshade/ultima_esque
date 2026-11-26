//! The calls the wildlife makes: the tones of one bird call, one cricket chirp and one
//! frog's croak, each as when it starts, at what pitch, and where between the ears.
//! Mirrors `renderer/audio/wildlife-calls.js`.
//!
//! - `wave.rs`: [`Wave`], the shape of a tone.
//! - `voice.rs`: [`Voice`], how every tone of one animal rises and dies away.
//! - `wildlife_call.rs`: [`WildlifeCall`] and its [`Tone`]s, one call worked out.
//! - `bird_call.rs`, `cricket_chirp.rs`, `frog_croak.rs`: each animal's call.

mod bird_call;
mod cricket_chirp;
mod frog_croak;
mod voice;
mod wave;
mod wildlife_call;

pub use bird_call::{
  BIRD_FROM, BIRD_FROM_RANGE, BIRD_GAP, BIRD_GAP_RANGE, BIRD_NOTES, BIRD_NOTES_RANGE, BIRD_PITCH,
  BIRD_PITCH_RANGE, BIRD_SLIDE_SECONDS, BIRD_TO, BIRD_TO_RANGE, BIRD_VOICE, bird_call_plan,
};
pub use cricket_chirp::{
  CRICKET_GAP, CRICKET_PITCH, CRICKET_PITCH_RANGE, CRICKET_PULSES, CRICKET_VOICE,
  cricket_chirp_plan,
};
pub use frog_croak::{
  FROG_GAP, FROG_PITCH, FROG_PITCH_RANGE, FROG_PULSES, FROG_PULSES_RANGE, FROG_RISE, FROG_VOICE,
  frog_croak_plan,
};
pub use voice::Voice;
pub use wave::Wave;
pub use wildlife_call::{PAN_SPAN, Tone, WildlifeCall};
