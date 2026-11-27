//! One continuous layer of filtered noise.

use rules::audio::{LAYER_EASE_SECONDS, LayerPlan};

use crate::synth::{Biquad, Eased, NoiseLoop, NoiseReader, Reach};

/// One continuous layer of the soundscape: the loop of noise played round and round at
/// its own speed, through its filter, at a loudness that eases toward what it is told.
/// `noiseLayer` in `renderer/audio/noise.js`. It starts silent and from the loop's start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseLayer {
  /// Where it is in the loop.
  reader: NoiseReader,
  /// Its filter.
  filter: Biquad,
  /// Its loudness, easing by the rules' [`LAYER_EASE_SECONDS`].
  gain: Eased,
  /// Its filter's frequency, easing by the same, in hertz.
  frequency: Eased,
}

impl NoiseLayer {
  /// The layer `plan` sets up, reading `noise`.
  #[must_use]
  pub fn new(plan: &LayerPlan, noise: &NoiseLoop) -> Self {
    Self {
      reader: NoiseReader::new(noise, 0.0, plan.rate, Reach::Looping),
      filter: Biquad::new(plan.filter, plan.frequency, plan.q, noise.sample_rate()),
      gain: Eased::at(0.0, LAYER_EASE_SECONDS),
      frequency: Eased::at(plan.frequency, LAYER_EASE_SECONDS),
    }
  }

  /// Sets the loudness easing toward `level`: `level` of the layer in noise.js.
  pub fn level(&mut self, level: f64) {
    self.gain.toward(level);
  }

  /// Sets the filter easing toward `frequency` hertz: `tune` of the layer in noise.js.
  pub fn tune(&mut self, frequency: f64) {
    self.frequency.toward(frequency);
  }

  /// How loud the layer is now.
  #[must_use]
  pub fn loudness(&self) -> f64 {
    self.gain.now()
  }

  /// The next sample of the layer, `seconds` after the last.
  pub fn next(&mut self, noise: &NoiseLoop, seconds: f64) -> f64 {
    let gain = self.gain.advance(seconds);

    self.filter.tune(self.frequency.advance(seconds));

    // The noise and its filter run on while the layer is silent, as Web Audio's do, so a
    // layer that is raised comes in with its filter already settled.
    self.filter.process(self.reader.next(noise)) * gain
  }
}
