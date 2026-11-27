//! One place in the loop of noise, moving through it as a sound plays.

use super::noise_loop::NoiseLoop;

/// How long a reader plays for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reach {
  /// Round and round the loop for as long as it is asked: a continuous layer
  /// (`source.loop = true`).
  Looping,
  /// Through this many seconds of the loop's samples, or to the loop's end if that comes
  /// first: `duration` of Web Audio's `start(when, offset, duration)`, which counts the
  /// noise played, not the time taken, so a reader played at half speed lasts twice as
  /// long.
  For(f64),
}

/// A place in the loop of noise and how fast it moves: Web Audio's
/// `AudioBufferSourceNode` with its `playbackRate`. Between two samples the noise is read
/// in a straight line from one to the next, as Chromium reads a buffer played at a rate
/// that is not 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseReader {
  /// Where in the loop the reader is, in samples, 0 up to the loop's length.
  position: f64,
  /// How many samples of the loop it moves on each sample it plays.
  step: f64,
  /// How many samples of the loop are left to play; infinite while looping.
  left: f64,
  /// Whether it goes round the loop.
  looping: bool,
}

impl NoiseReader {
  /// A reader of `noise` that starts `offset` seconds into it and plays at `rate` times
  /// its speed for `reach`.
  #[must_use]
  pub fn new(noise: &NoiseLoop, offset: f64, rate: f64, reach: Reach) -> Self {
    let samples_a_second = noise.sample_rate();
    let (left, looping) = match reach {
      Reach::Looping => (f64::INFINITY, true),
      Reach::For(seconds) => (seconds.max(0.0) * samples_a_second, false),
    };

    Self {
      position: (offset.max(0.0) * samples_a_second).min(length_of(noise)),
      step: rate.max(0.0),
      left,
      looping,
    }
  }

  /// Whether the reader has played all it was to play.
  #[must_use]
  pub fn finished(&self, noise: &NoiseLoop) -> bool {
    self.left <= 0.0 || (!self.looping && self.position >= length_of(noise))
  }

  /// The next sample of noise, and the reader moved on; silence once it has finished.
  pub fn next(&mut self, noise: &NoiseLoop) -> f64 {
    if self.finished(noise) {
      return 0.0;
    }

    let length = length_of(noise);
    let whole = self.position.floor();
    let share = self.position - whole;
    // `whole` is at least 0 and below the loop's length, which is a usize.
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a sample index from 0 to below the loop's length"
    )]
    let index = whole as usize;
    let after = if index + 1 < noise.len() {
      index + 1
    } else if self.looping {
      0
    } else {
      // Past the last sample of a buffer that does not loop there is nothing.
      noise.len()
    };
    let value = noise.sample(index) + (noise.sample(after) - noise.sample(index)) * share;

    self.position += self.step;
    self.left -= self.step;

    if self.looping && self.position >= length {
      self.position = self.position.rem_euclid(length);
    }

    value
  }
}

/// The loop's length in samples, as a number to measure positions against.
fn length_of(noise: &NoiseLoop) -> f64 {
  // A few seconds of samples: far below 2^53, so held exactly.
  #[expect(
    clippy::cast_precision_loss,
    reason = "a count of a few hundred thousand samples is exact in a double"
  )]
  let length = noise.len() as f64;

  length
}
