//! One tone of an animal's call, playing.

use rules::audio::{BIRD_SLIDE_SECONDS, Tone, Voice};

use crate::synth::{Approach, Oscillator, Timeline, stereo_pan};

/// One tone of a call: an oscillator whose pitch may slide, through a gain that rises in a
/// straight line and dies away, put between the ears, cut off at its voice's `stop`. The
/// nodes `playBirdCall`, `playCricketChirp` and `playFrogCroak` in
/// `renderer/audio/wildlife.js` make for each tone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToneVoice {
  /// The wave.
  oscillator: Oscillator,
  /// Its pitch over time, in hertz.
  pitch: Timeline,
  /// Its loudness over time.
  gain: Timeline,
  /// When it is cut off, in seconds of the mixer's clock.
  stop: f64,
  /// How much of it each ear hears.
  ears: [f64; 2],
}

impl ToneVoice {
  /// The tone `tone` of a call in `voice` at `level`, put at `pan`, for a call that starts
  /// at `now` seconds of the mixer's clock, on a device of `sample_rate` samples a second.
  ///
  /// Its gain is set to 0 at the tone's start, rises in a straight line to `level` by
  /// `voice.attack`, and comes to `voice.fade_to` by `voice.fade`: exponentially where that
  /// is above 0, in a straight line where it is 0 (an exponential ramp cannot reach 0), as
  /// the voice's own description says and wildlife.js does. A tone with a `slide_to` (a
  /// bird's whistle) slides there exponentially over `BIRD_SLIDE_SECONDS`.
  #[must_use]
  pub fn new(voice: &Voice, tone: &Tone, pan: f64, level: f64, now: f64, sample_rate: f64) -> Self {
    let start = now + tone.start;
    let fall = if voice.fade_to > 0.0 {
      Approach::Exponential
    } else {
      Approach::Linear
    };
    let pitch = Timeline::starting(start, tone.frequency);

    Self {
      oscillator: Oscillator::new(voice.wave, sample_rate),
      pitch: match tone.slide_to {
        Some(slide_to) => pitch.then(Approach::Exponential, slide_to, start + BIRD_SLIDE_SECONDS),
        None => pitch,
      },
      gain: Timeline::starting(start, 0.0)
        .then(Approach::Linear, level, start + voice.attack)
        .then(fall, voice.fade_to, start + voice.fade),
      stop: start + voice.stop,
      ears: stereo_pan(pan),
    }
  }

  /// Whether the tone has been cut off by `now`.
  #[must_use]
  pub fn finished(&self, now: f64) -> bool {
    now >= self.stop
  }

  /// How loud the tone is at `now`; before it starts, how loud it will get.
  #[must_use]
  pub fn loudness(&self, now: f64) -> f64 {
    if now < self.gain.start() {
      self.gain.peak()
    } else {
      self.gain.value_at(now)
    }
  }

  /// The tone's sample at `now` for each ear; silence before it starts and after it stops.
  pub fn next(&mut self, now: f64) -> [f64; 2] {
    if now < self.gain.start() || self.finished(now) {
      return [0.0, 0.0];
    }

    let sample = self.oscillator.next(self.pitch.value_at(now)) * self.gain.value_at(now);

    [sample * self.ears[0], sample * self.ears[1]]
  }
}
