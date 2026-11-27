//! The whole soundscape, mixed sample by sample.

use rules::audio::{Layer, LayerLevels, MUTE_EASE_SECONDS, layer_plan};

use super::command::Command;
use super::noise_layer::NoiseLayer;
use super::noise_voice::NoiseVoice;
use super::tone_voice::ToneVoice;
use super::voice::Voice;
use super::voice_pool::VoicePool;
use crate::synth::{Eased, NoiseLoop, soft_clip};

/// How many continuous layers there are: one for each of the rules' [`Layer`]s.
const LAYERS: usize = Layer::ALL.len();

/// The soundscape's mixer: the loop of noise, the continuous layers, the short sounds
/// playing and the level the whole is let out at, turned into samples for two ears. What
/// the browser's `AudioContext` and the nodes `renderer/audio/soundscape.js` builds in it
/// do, with no audio device: the same commands give the same samples, so it can be heard
/// through a device or written to a file alike.
///
/// Everything it needs is made in [`Mixer::new`]; after that, [`Mixer::apply`] and
/// [`Mixer::render`] neither allocate nor free, take no lock and draw no random number,
/// so they can run on an audio thread.
#[derive(Debug, Clone, PartialEq)]
pub struct Mixer {
  /// Samples a second.
  sample_rate: f64,
  /// Seconds a sample lasts.
  sample_seconds: f64,
  /// Samples mixed since the start.
  samples: u64,
  /// The loop of noise everything is made from.
  noise: NoiseLoop,
  /// The continuous layers, in the order of [`Layer::ALL`].
  layers: [NoiseLayer; LAYERS],
  /// The short sounds playing.
  voices: VoicePool,
  /// The level the whole mix is let out at, easing by the rules' [`MUTE_EASE_SECONDS`].
  master: Eased,
}

impl Mixer {
  /// A mixer for a device that plays `sample_rate` samples a second, letting the mix out
  /// at `master` (0–1). As `wake` in `renderer/audio/soundscape.js` does, it first fills
  /// the loop of noise from `random` (one draw a sample) and then starts each layer in the
  /// order [`Layer::ALL`] lists them (one draw each, for its speed); every layer starts
  /// silent. This allocates the loop: make the mixer before handing it to an audio thread.
  pub fn new(sample_rate: u32, master: f64, random: &mut impl FnMut() -> f64) -> Self {
    let noise = NoiseLoop::new(sample_rate, random);
    let layers = Layer::ALL.map(|layer| {
      let filter = layer.filter();

      NoiseLayer::new(
        &layer_plan(filter.filter, filter.frequency, Some(filter.q), random),
        &noise,
      )
    });
    let rate = noise.sample_rate();

    Self {
      sample_rate: rate,
      sample_seconds: 1.0 / rate,
      samples: 0,
      noise,
      layers,
      voices: VoicePool::default(),
      master: Eased::at(master, MUTE_EASE_SECONDS),
    }
  }

  /// Samples a second.
  #[must_use]
  pub fn sample_rate(&self) -> f64 {
    self.sample_rate
  }

  /// The mixer's clock: seconds of sound mixed so far.
  #[must_use]
  pub fn now(&self) -> f64 {
    // A count of samples is exact in a double for longer than any run lasts (2^53 samples
    // is six thousand years at 48 kHz).
    #[expect(
      clippy::cast_precision_loss,
      reason = "a count of samples is exact in a double for millennia"
    )]
    let samples = self.samples as f64;

    samples * self.sample_seconds
  }

  /// How many short sounds are playing or waiting to start.
  #[must_use]
  pub fn voices_playing(&self) -> usize {
    self.voices.playing()
  }

  /// How many short sounds were dropped to make room for newer ones.
  #[must_use]
  pub fn voices_dropped(&self) -> u64 {
    self.voices.dropped()
  }

  /// How loud each continuous layer is now, in the order of [`Layer::ALL`].
  #[must_use]
  pub fn layer_loudness(&self) -> [f64; LAYERS] {
    self.layers.map(|layer| layer.loudness())
  }

  /// Does what `command` says, from now.
  pub fn apply(&mut self, command: &Command) {
    let now = self.now();

    match *command {
      Command::Levels { levels, gust_tune } => {
        for (layer, kind) in self.layers.iter_mut().zip(Layer::ALL) {
          layer.level(level_of(&levels, kind));
        }

        if let Some(gust) = self.layers.get_mut(index_of(Layer::Gust)) {
          gust.tune(gust_tune);
        }
      }
      Command::Burst(plan) => {
        self.voices.start(
          Voice::Noise(NoiseVoice::burst(&plan, &self.noise, now)),
          now,
        );
      }
      Command::Tone {
        voice,
        tone,
        pan,
        level,
      } => {
        let tone = ToneVoice::new(&voice, &tone, pan, level, now, self.sample_rate);

        self.voices.start(Voice::Tone(tone), now);
      }
      Command::Thunder { delay, plan } => {
        let roll = NoiseVoice::thunder(&plan, &self.noise, now, delay);

        self.voices.start(Voice::Noise(roll), now);
      }
      Command::Master(level) => self.master.toward(level),
    }
  }

  /// Fills `frames` with the next samples of the mix, left and right, each within full
  /// scale.
  pub fn render(&mut self, frames: &mut [[f32; 2]]) {
    for frame in frames {
      let now = self.now();
      let mut layers = 0.0;

      for layer in &mut self.layers {
        layers += layer.next(&self.noise, self.sample_seconds);
      }

      // The layers are sounds of one channel, heard the same in both ears.
      let [left, right] = self.voices.next(&self.noise, now);
      let master = self.master.advance(self.sample_seconds);

      // Within full scale, so the narrowing to single precision loses only precision.
      #[expect(
        clippy::cast_possible_truncation,
        reason = "a sample within -1 to 1, narrowed to single precision"
      )]
      let out = [
        soft_clip((layers + left) * master) as f32,
        soft_clip((layers + right) * master) as f32,
      ];

      *frame = out;
      self.samples += 1;
    }
  }
}

/// Where `layer` stands in [`Layer::ALL`].
fn index_of(layer: Layer) -> usize {
  Layer::ALL
    .iter()
    .position(|each| *each == layer)
    .unwrap_or(0)
}

/// The level `levels` gives `layer`.
fn level_of(levels: &LayerLevels, layer: Layer) -> f64 {
  match layer {
    Layer::Wind => levels.wind,
    Layer::Gust => levels.gust,
    Layer::Rain => levels.rain,
    Layer::Patter => levels.patter,
    Layer::Surf => levels.surf,
    Layer::Deep => levels.deep,
    Layer::Fire => levels.fire,
  }
}
