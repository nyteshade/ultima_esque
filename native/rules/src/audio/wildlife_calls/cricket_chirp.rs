//! One cricket chirp: a burst of very fast, high pulses.

use super::voice::Voice;
use super::wave::Wave;
use super::wildlife_call::{Tone, WildlifeCall, pan_of};

/// A cricket's pulses are buzzy and very short. Same values as `CRICKET_VOICE` in
/// wildlife-calls.js.
pub const CRICKET_VOICE: Voice = Voice {
  wave: Wave::Triangle,
  attack: 0.004,
  fade: 0.02,
  fade_to: 0.0,
  stop: 0.025,
};

/// A cricket's pitch is between this and this plus [`CRICKET_PITCH_RANGE`], in hertz.
/// Same value as `CRICKET_PITCH`.
pub const CRICKET_PITCH: f64 = 4200.0;

/// See [`CRICKET_PITCH`]. Same value as `CRICKET_PITCH_RANGE`.
pub const CRICKET_PITCH_RANGE: f64 = 900.0;

/// Pulses in one chirp. Same value as `CRICKET_PULSES`.
pub const CRICKET_PULSES: u32 = 7;

/// The time from one pulse of a chirp to the next, in seconds. Same value as
/// `CRICKET_GAP`.
pub const CRICKET_GAP: f64 = 0.028;

/// Works out one cricket chirp as loud as `level`, 0–1. `random` is a source of numbers
/// from 0 up to but not 1, as `Math.random` is, drawn in order: the pitch, then where
/// between the ears.
pub fn cricket_chirp_plan(level: f64, random: &mut impl FnMut() -> f64) -> WildlifeCall {
  let pitch = CRICKET_PITCH + random() * CRICKET_PITCH_RANGE;
  let pan = pan_of(random());
  let tones = (0..CRICKET_PULSES)
    .map(|pulse| Tone {
      start: f64::from(pulse) * CRICKET_GAP,
      frequency: pitch,
      slide_to: None,
    })
    .collect();

  WildlifeCall { pan, level, tones }
}
