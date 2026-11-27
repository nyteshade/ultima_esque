//! Renders the continuous layers alone at fixed levels and prints how they measure, for
//! comparing the mixer with the browser's Web Audio graph at the same levels.
//!
//! `cargo run --release -p sound --example steady_layers -- WIND GUST RAIN PATTER SURF DEEP
//! FIRE [GUST_TUNE]`: seven levels, 0–1, in the order of `rules::audio::Layer::ALL`, and
//! the gusts' filter in hertz (default 700, the layer's own). The layers ease up from
//! silence for [`SETTLE_SECONDS`]; the following [`MEASURED_SECONDS`] are measured.

use rules::audio::{LayerLevels, MASTER_LEVEL};
use sound::{Command, Measurement, Mixer};

/// Samples a second: the browser's offline context is made at the same rate.
const RATE: u32 = 48_000;

/// How long the layers are given to ease up to their levels, in seconds: ten of the rules'
/// `LAYER_EASE_SECONDS`, after which e^-10 of the gap is left.
const SETTLE_SECONDS: usize = 4;

/// How long is measured after that, in seconds.
const MEASURED_SECONDS: usize = 4;

/// The gusts' filter where none is given: the layer's own frequency.
const GUST_FREQUENCY: f64 = 700.0;

/// The seed of the noise: any fixed number.
const SEED: u32 = 1;

/// Reads the levels, renders and prints the measurement.
fn main() {
  let numbers: Vec<f64> = std::env::args()
    .skip(1)
    .filter_map(|argument| argument.parse().ok())
    .collect();
  let level = |index: usize| numbers.get(index).copied().unwrap_or(0.0);
  let mut generator = world::rng::Mulberry32::new(SEED);
  let mut mixer = Mixer::new(RATE, MASTER_LEVEL, &mut || generator.next_f64());

  mixer.apply(&Command::Levels {
    levels: LayerLevels {
      wind: level(0),
      gust: level(1),
      rain: level(2),
      patter: level(3),
      surf: level(4),
      deep: level(5),
      fire: level(6),
    },
    gust_tune: numbers.get(7).copied().unwrap_or(GUST_FREQUENCY),
  });

  let per_second = usize::try_from(RATE).unwrap_or(usize::MAX);
  let mut settling = vec![[0.0; 2]; SETTLE_SECONDS * per_second];
  let mut measured = vec![[0.0; 2]; MEASURED_SECONDS * per_second];

  mixer.render(&mut settling);
  mixer.render(&mut measured);
  println!("{}", Measurement::of(&measured, f64::from(RATE)).line());
}
