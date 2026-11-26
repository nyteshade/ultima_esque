//! One frog's croak: a low, rasping note made of slow pulses, rising a little.

use super::voice::Voice;
use super::wave::Wave;
use super::wildlife_call::{Tone, WildlifeCall, pan_of};

/// A frog rasps: slow, harsh pulses. Same values as `FROG_VOICE` in wildlife-calls.js.
pub const FROG_VOICE: Voice = Voice {
  wave: Wave::Sawtooth,
  attack: 0.008,
  fade: 0.036,
  fade_to: 0.0,
  stop: 0.04,
};

/// A frog's pitch is between this and this plus [`FROG_PITCH_RANGE`], in hertz. Same
/// value as `FROG_PITCH`.
pub const FROG_PITCH: f64 = 170.0;

/// See [`FROG_PITCH`]. Same value as `FROG_PITCH_RANGE`.
pub const FROG_PITCH_RANGE: f64 = 110.0;

/// A croak has from this many pulses to this many plus [`FROG_PULSES_RANGE`], less one.
/// Same value as `FROG_PULSES`.
pub const FROG_PULSES: f64 = 5.0;

/// See [`FROG_PULSES`]. Same value as `FROG_PULSES_RANGE`.
pub const FROG_PULSES_RANGE: f64 = 4.0;

/// The time from one pulse of a croak to the next, in seconds. Same value as `FROG_GAP`.
pub const FROG_GAP: f64 = 0.045;

/// Each pulse of a croak is this share of the frog's pitch higher than the one before.
/// Same value as `FROG_RISE`.
pub const FROG_RISE: f64 = 0.03;

/// Works out one frog's croak as loud as `level`, 0–1. `random` is a source of numbers
/// from 0 up to but not 1, as `Math.random` is, drawn in order: the pitch, how many
/// pulses, then where between the ears.
pub fn frog_croak_plan(level: f64, random: &mut impl FnMut() -> f64) -> WildlifeCall {
  let pitch = FROG_PITCH + random() * FROG_PITCH_RANGE;
  let pulses = FROG_PULSES + (random() * FROG_PULSES_RANGE).floor();
  let pan = pan_of(random());
  let mut tones = Vec::new();
  // Counted as JavaScript counts, in a double: the count multiplies the gap and the rise.
  let mut pulse = 0.0;

  while pulse < pulses {
    tones.push(Tone {
      start: pulse * FROG_GAP,
      frequency: pitch * (1.0 + pulse * FROG_RISE),
      slide_to: None,
    });
    pulse += 1.0;
  }

  WildlifeCall { pan, level, tones }
}
