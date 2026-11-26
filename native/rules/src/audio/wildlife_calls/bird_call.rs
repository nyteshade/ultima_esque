//! One bird call: a few quick whistles that slide in pitch.

use super::voice::Voice;
use super::wave::Wave;
use super::wildlife_call::{Tone, WildlifeCall, pan_of};

/// A bird whistles: pure tones, quick to rise and gone in under a tenth of a second. Same
/// values as `BIRD_VOICE` in wildlife-calls.js.
pub const BIRD_VOICE: Voice = Voice {
  wave: Wave::Sine,
  attack: 0.012,
  fade: 0.08,
  fade_to: 0.0005,
  stop: 0.1,
};

/// How long a whistle takes to slide from its first pitch to its last, in seconds. Same
/// value as `BIRD_SLIDE_SECONDS`.
pub const BIRD_SLIDE_SECONDS: f64 = 0.07;

/// A bird's own pitch is between this and this plus [`BIRD_PITCH_RANGE`], in hertz. Same
/// value as `BIRD_PITCH`.
pub const BIRD_PITCH: f64 = 2200.0;

/// See [`BIRD_PITCH`]. Same value as `BIRD_PITCH_RANGE`.
pub const BIRD_PITCH_RANGE: f64 = 2400.0;

/// A call has from this many whistles to this many plus [`BIRD_NOTES_RANGE`], less one.
/// Same value as `BIRD_NOTES`.
pub const BIRD_NOTES: f64 = 2.0;

/// See [`BIRD_NOTES`]. Same value as `BIRD_NOTES_RANGE`.
pub const BIRD_NOTES_RANGE: f64 = 4.0;

/// Whistles follow each other by this plus up to [`BIRD_GAP_RANGE`], in seconds. Same
/// value as `BIRD_GAP`.
pub const BIRD_GAP: f64 = 0.09;

/// See [`BIRD_GAP`]. Same value as `BIRD_GAP_RANGE`.
pub const BIRD_GAP_RANGE: f64 = 0.06;

/// A whistle starts at this share of the bird's pitch, plus up to [`BIRD_FROM_RANGE`].
/// Same value as `BIRD_FROM`.
pub const BIRD_FROM: f64 = 0.9;

/// See [`BIRD_FROM`]. Same value as `BIRD_FROM_RANGE`.
pub const BIRD_FROM_RANGE: f64 = 0.3;

/// A whistle ends at this share of the bird's pitch, plus up to [`BIRD_TO_RANGE`]. Same
/// value as `BIRD_TO`.
pub const BIRD_TO: f64 = 0.7;

/// See [`BIRD_TO`]. Same value as `BIRD_TO_RANGE`.
pub const BIRD_TO_RANGE: f64 = 0.8;

/// Works out one bird call as loud as `level`, 0–1. `random` is a source of numbers from
/// 0 up to but not 1, as `Math.random` is, drawn in order: the bird's pitch, how many
/// whistles, where between the ears, then for each whistle its gap, its first pitch and
/// its last.
pub fn bird_call_plan(level: f64, random: &mut impl FnMut() -> f64) -> WildlifeCall {
  let base = BIRD_PITCH + random() * BIRD_PITCH_RANGE;
  let notes = BIRD_NOTES + (random() * BIRD_NOTES_RANGE).floor();
  let pan = pan_of(random());
  let mut tones = Vec::new();
  // Counted as JavaScript counts, in a double: the count multiplies the gap.
  let mut note = 0.0;

  while note < notes {
    let start = note * (BIRD_GAP + random() * BIRD_GAP_RANGE);
    let frequency = base * (BIRD_FROM + random() * BIRD_FROM_RANGE);
    let slide_to = base * (BIRD_TO + random() * BIRD_TO_RANGE);

    tones.push(Tone {
      start,
      frequency,
      slide_to: Some(slide_to),
    });
    note += 1.0;
  }

  WildlifeCall { pan, level, tones }
}
