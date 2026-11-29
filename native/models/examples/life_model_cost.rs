//! Times building the ship's and the camp's models, the two `LifeModels::of` builds on the
//! frame's own thread at startup, to see whether they are worth moving to a worker.
//!
//! `cargo run --release -p models --example life_model_cost`: the first build of a process
//! at quality 2, as startup makes it, then the median of [`RUNS`] builds of each at
//! quality 1 and 2. The figures are in the doc comment on `LifeModels::of`
//! (`game/src/life/life_models.rs`).

use std::time::Instant;

use models::{Camp, Cog, Modelled};

/// How many runs each figure is the median of.
const RUNS: usize = 5;

/// The quality the window builds at unless told otherwise, and the one it is moving to.
const QUALITIES: [f64; 2] = [1.0, 2.0];

/// The median of `RUNS` builds of `build`, in milliseconds.
fn median(mut build: impl FnMut()) -> f64 {
  let mut took: Vec<f64> = (0..RUNS)
    .map(|_| {
      let began = Instant::now();
      build();
      began.elapsed().as_secs_f64() * 1000.0
    })
    .collect();
  took.sort_by(f64::total_cmp);
  took[RUNS / 2]
}

/// Times the first build of a process and then each quality's, and prints them.
fn main() {
  // The very first builds of the process, as startup makes them: nothing is warm yet.
  let began = Instant::now();
  let cog = Cog.lods(QUALITIES[1]);
  let camp = Camp.lods(QUALITIES[1]);
  let cold = began.elapsed().as_secs_f64() * 1000.0;

  println!(
    "first build of the process at quality {}: {cold:.3} ms",
    QUALITIES[1]
  );
  std::hint::black_box((cog, camp));

  for quality in QUALITIES {
    let cog = median(|| {
      std::hint::black_box(Cog.lods(quality));
    });
    let camp = median(|| {
      std::hint::black_box(Camp.lods(quality));
    });

    println!(
      "quality {quality}: cog {cog:.3} ms, camp {camp:.3} ms, both {:.3} ms",
      cog + camp
    );
  }
}
