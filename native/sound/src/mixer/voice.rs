//! One short sound the mixer is playing.

use super::noise_voice::NoiseVoice;
use super::tone_voice::ToneVoice;
use crate::synth::NoiseLoop;

/// One short sound playing: a tone of a call, or a stretch of filtered noise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Voice {
  /// A tone of an animal's call.
  Tone(ToneVoice),
  /// A footstep, a crackle or a roll of thunder.
  Noise(NoiseVoice),
}

impl Voice {
  /// Whether it has played out by `now` seconds of the mixer's clock.
  #[must_use]
  pub fn finished(&self, noise: &NoiseLoop, now: f64) -> bool {
    match self {
      Self::Tone(tone) => tone.finished(now),
      Self::Noise(burst) => burst.finished(noise),
    }
  }

  /// How loud it is at `now`; before it starts, how loud it will get.
  #[must_use]
  pub fn loudness(&self, now: f64) -> f64 {
    match self {
      Self::Tone(tone) => tone.loudness(now),
      Self::Noise(burst) => burst.loudness(now),
    }
  }

  /// Its sample at `now` for each ear. A sound of noise is heard the same in both, as Web
  /// Audio plays a sound of one channel into a mix of two.
  pub fn next(&mut self, noise: &NoiseLoop, now: f64) -> [f64; 2] {
    match self {
      Self::Tone(tone) => tone.next(now),
      Self::Noise(burst) => {
        let sample = burst.next(noise, now);

        [sample, sample]
      }
    }
  }
}
