//! One short sound of filtered noise, playing: a footstep, a crackle, a roll of thunder.

use rules::audio::{
  BURST_END_LEVEL, BurstPlan, THUNDER_ATTACK_SECONDS, THUNDER_CLOSE_SECONDS, THUNDER_END_LEVEL,
  THUNDER_FADE_SECONDS, THUNDER_FILTER, THUNDER_FROM, THUNDER_RATE, THUNDER_SECONDS, THUNDER_TO,
  ThunderPlan,
};

use crate::synth::{Approach, Biquad, NoiseLoop, NoiseReader, Reach, Timeline};

/// The speed a burst plays the loop of noise at: its recorded speed, as `playBurst` leaves
/// `playbackRate` at Web Audio's default of 1.
const BURST_RATE: f64 = 1.0;

/// The sharpness of thunder's filter: Web Audio's default Q of 1, which `thunder` in
/// soundscape.js does not change. For a lowpass filter it is in decibels.
const THUNDER_Q: f64 = 1.0;

/// A stretch of the loop of noise through a filter whose frequency may move, at a
/// loudness drawn by a timeline, heard the same in both ears (a sound of one channel, as
/// Web Audio plays it into a mix of two). It starts at its gain's first point and ends
/// when the noise it was to play has been played.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseVoice {
  /// Where it is in the loop.
  reader: NoiseReader,
  /// Its filter.
  filter: Biquad,
  /// Its filter's frequency over time, in hertz, where it moves.
  pitch: Option<Timeline>,
  /// Its loudness over time.
  gain: Timeline,
}

impl NoiseVoice {
  /// A burst worked out by the rules' `burst_plan`, starting at `now` seconds of the
  /// mixer's clock: `playBurst` in `renderer/audio/noise.js`. Its gain starts at the
  /// plan's level and falls exponentially to `BURST_END_LEVEL` over the plan's `seconds`;
  /// its noise plays from the plan's offset for the plan's duration.
  #[must_use]
  pub fn burst(plan: &BurstPlan, noise: &NoiseLoop, now: f64) -> Self {
    Self {
      reader: NoiseReader::new(noise, plan.offset, BURST_RATE, Reach::For(plan.duration)),
      filter: Biquad::new(plan.filter, plan.frequency, plan.q, noise.sample_rate()),
      pitch: None,
      gain: Timeline::starting(now, plan.level).then(
        Approach::Exponential,
        BURST_END_LEVEL,
        now + plan.seconds,
      ),
    }
  }

  /// A roll of thunder worked out by the rules' `thunder_plan`, starting `delay` seconds
  /// after `now` on the mixer's clock: `thunder` in `renderer/audio/soundscape.js`. The
  /// noise is played slowed, through a lowpass filter that closes exponentially from
  /// `THUNDER_FROM` to `THUNDER_TO` hertz; the gain rises in a straight line from silence
  /// to the plan's level and dies away exponentially to `THUNDER_END_LEVEL`, where it
  /// holds until the noise runs out.
  #[must_use]
  pub fn thunder(plan: &ThunderPlan, noise: &NoiseLoop, now: f64, delay: f64) -> Self {
    let start = now + delay.max(0.0);

    Self {
      reader: NoiseReader::new(
        noise,
        plan.offset,
        THUNDER_RATE,
        Reach::For(THUNDER_SECONDS),
      ),
      filter: Biquad::new(THUNDER_FILTER, THUNDER_FROM, THUNDER_Q, noise.sample_rate()),
      pitch: Some(Timeline::starting(start, THUNDER_FROM).then(
        Approach::Exponential,
        THUNDER_TO,
        start + THUNDER_CLOSE_SECONDS,
      )),
      gain: Timeline::starting(start, 0.0)
        .then(Approach::Linear, plan.level, start + THUNDER_ATTACK_SECONDS)
        .then(
          Approach::Exponential,
          THUNDER_END_LEVEL,
          start + THUNDER_FADE_SECONDS,
        ),
    }
  }

  /// Whether all the noise it was to play has been played.
  #[must_use]
  pub fn finished(&self, noise: &NoiseLoop) -> bool {
    self.reader.finished(noise)
  }

  /// How loud it is at `now`; before it starts, how loud it will get.
  #[must_use]
  pub fn loudness(&self, now: f64) -> f64 {
    if now < self.gain.start() {
      self.gain.peak()
    } else {
      self.gain.value_at(now)
    }
  }

  /// Its sample at `now`; silence before it starts.
  pub fn next(&mut self, noise: &NoiseLoop, now: f64) -> f64 {
    if now < self.gain.start() {
      return 0.0;
    }

    if let Some(pitch) = &self.pitch {
      self.filter.tune(pitch.value_at(now));
    }

    self.filter.process(self.reader.next(noise)) * self.gain.value_at(now)
  }
}
