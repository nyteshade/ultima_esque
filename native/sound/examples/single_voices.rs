//! Renders one short sound of each kind alone and prints how it measures, for comparing
//! the mixer's voices with the browser's Web Audio nodes playing the same plans.
//!
//! `cargo run --release -p sound --example single_voices`: a roll of thunder, a footstep
//! on stone, and one tone of a bird, a cricket and a frog, each in [`SECONDS`] of sound
//! from a fresh mixer whose noise is seeded with [`SEED`]; then the worst the mixer can be
//! asked to do, every layer and every place of its pool playing a roll of thunder (the
//! dearest voice: its filter is tuned afresh as it plays), timed against real time.

use std::time::Instant;

use rules::audio::{
  BIRD_VOICE, BurstPlan, CRICKET_VOICE, FROG_VOICE, FilterShape, LayerLevels, MASTER_LEVEL,
  ThunderPlan, Tone,
};
use sound::{Command, Measurement, Mixer, POOL_SIZE, loudness_track};

/// Samples a second: the browser's offline context is made at the same rate.
const RATE: u32 = 48_000;

/// How long each sound is rendered for, in seconds: the whole of a roll of thunder that
/// starts half a second in (its noise lasts 3.6 s at 0.35 of its speed: past 10 s).
const SECONDS: usize = 12;

/// The seed of the noise: any fixed number.
const SEED: u32 = 1;

/// The window the loudest moment is found in, in frames: 50 ms.
const WINDOW: usize = 2400;

/// The level every layer and roll plays at in the worst case: loud, but every part of
/// the work is the same at any level.
const WORST_LEVEL: f64 = 0.2;

/// How far apart in the noise the worst case's rolls start, in seconds.
const ROLL_SPACING: f64 = 0.03;

/// Where the gusts' filter sits in the worst case, in hertz: as high as a full wind puts it
/// (`GUST_TUNE` + `GUST_TUNE_RISE`, 1000 Hz), less a little so it is still moving.
const WORST_GUST_TUNE: f64 = 900.0;

/// A share as a percentage.
const PERCENT: f64 = 100.0;

/// Reads nothing, renders each sound and prints its measurement.
fn main() {
  let tone = |start, frequency, slide_to| Tone {
    start,
    frequency,
    slide_to,
  };
  let sounds = [
    (
      "thunder",
      Command::Thunder {
        delay: 0.5,
        plan: ThunderPlan {
          level: 0.3,
          offset: 0.5,
        },
      },
    ),
    (
      "stone step",
      Command::Burst(BurstPlan {
        filter: FilterShape::Bandpass,
        frequency: 1500.0,
        q: 2.2,
        level: 0.29,
        seconds: 0.07,
        offset: 1.3,
        duration: 0.09,
      }),
    ),
    (
      "bird tone",
      Command::Tone {
        voice: BIRD_VOICE,
        tone: tone(0.1, 3000.0, Some(2400.0)),
        pan: 0.3,
        level: 0.1,
      },
    ),
    (
      "cricket pulse",
      Command::Tone {
        voice: CRICKET_VOICE,
        tone: tone(0.1, 4500.0, None),
        pan: -0.5,
        level: 0.04,
      },
    ),
    (
      "frog pulse",
      Command::Tone {
        voice: FROG_VOICE,
        tone: tone(0.1, 200.0, None),
        pan: 0.0,
        level: 0.07,
      },
    ),
  ];
  let per_second = usize::try_from(RATE).unwrap_or(usize::MAX);

  for (name, command) in sounds {
    let mut generator = world::rng::Mulberry32::new(SEED);
    let mut mixer = Mixer::new(RATE, MASTER_LEVEL, &mut || generator.next_f64());
    let mut frames = vec![[0.0; 2]; SECONDS * per_second];

    mixer.apply(&command);
    mixer.render(&mut frames);

    let track = loudness_track(&frames, WINDOW);
    let loudest = track
      .iter()
      .enumerate()
      .max_by(|a, b| a.1.total_cmp(b.1))
      .map_or(0, |(index, _)| index);

    println!(
      "{name}: {}; loudest 50 ms from {:.2} s",
      Measurement::of(&frames, f64::from(RATE)).line(),
      f64::from(u32::try_from(loudest * WINDOW).unwrap_or(u32::MAX)) / f64::from(RATE)
    );
  }

  let mut generator = world::rng::Mulberry32::new(SEED);
  let mut mixer = Mixer::new(RATE, MASTER_LEVEL, &mut || generator.next_f64());
  let mut frames = vec![[0.0; 2]; SECONDS * per_second];
  let mut offset = 0.0;

  mixer.apply(&Command::Levels {
    levels: LayerLevels {
      wind: WORST_LEVEL,
      gust: WORST_LEVEL,
      rain: WORST_LEVEL,
      patter: WORST_LEVEL,
      surf: WORST_LEVEL,
      deep: WORST_LEVEL,
      fire: WORST_LEVEL,
    },
    gust_tune: WORST_GUST_TUNE,
  });

  for _ in 0..POOL_SIZE {
    mixer.apply(&Command::Thunder {
      delay: 0.0,
      plan: ThunderPlan {
        level: WORST_LEVEL,
        offset,
      },
    });
    offset += ROLL_SPACING;
  }

  let began = Instant::now();

  mixer.render(&mut frames);

  let took = began.elapsed().as_secs_f64();
  let played = f64::from(u32::try_from(SECONDS).unwrap_or(u32::MAX));

  println!(
    "worst case, 7 layers and {POOL_SIZE} rolls of thunder: {took:.3} s to mix {played} s, \
     {:.2}% of real time on one core; peak {:.1} dBFS",
    took / played * PERCENT,
    Measurement::decibels(Measurement::of(&frames, f64::from(RATE)).peak)
  );
}
