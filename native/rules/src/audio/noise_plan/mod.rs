//! The figures of the soundscape's noise: the samples of the loop every hiss, rush and
//! rumble is made from, how a continuous layer of it is set up and how one short burst
//! of it is shaped. Mirrors `renderer/audio/noise-plan.js`.
//!
//! - `noise_samples.rs`: [`fill_noise`] and [`noise_length`], the loop itself.
//! - `layer_plan.rs`: [`LayerPlan`], one continuous layer, with [`layer_plan`].
//! - `burst_shape.rs`: [`BurstShape`], what a burst is asked to be.
//! - `burst_plan.rs`: [`BurstPlan`], one burst worked out, with [`burst_plan`].

mod burst_plan;
mod burst_shape;
mod layer_plan;
mod noise_samples;

pub use burst_plan::{
  BURST_END_LEVEL, BURST_Q, BURST_START_RANGE, BURST_TAIL_SECONDS, BURST_TUNE, BURST_TUNE_RANGE,
  BurstPlan, burst_plan,
};
pub use burst_shape::BurstShape;
pub use layer_plan::{
  LAYER_EASE_SECONDS, LAYER_Q, LAYER_RATE, LAYER_RATE_RANGE, LayerPlan, layer_plan,
};
pub use noise_samples::{NOISE_SECONDS, SAMPLE_SPAN, fill_noise, noise_length};
