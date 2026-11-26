//! Which sounds play, how loud, and what each is made of, as plain figures with no audio
//! device. Mirrors the rules in `renderer/audio/`, one rule to a file.
//!
//! - `listener/`: what there is to hear by where the listener stands, out in the world
//!   and inside a place, as a [`SoundScene`].
//! - `soundscape_levels/`: the continuous layers of noise and how loud each should be.
//! - `soundscape_events/`: when a footstep, an animal's call or a crackle starts.
//! - `wildlife_calls/`: the tones of a bird call, a cricket chirp and a frog's croak.
//! - `noise_plan/`: the loop of noise, a layer of it and a burst of it.
//! - `thunder_roll.rs`: one roll of thunder.
//! - `automation.rs`: how a level eases and ramps between the figures it is handed, for
//!   the native mixer, which has no Web Audio to run those curves for it.
//! - `filter_shape.rs`, `sound_scene.rs`, `underfoot.rs`: the types they share.

mod automation;
mod filter_shape;
mod listener;
mod noise_plan;
mod sound_scene;
mod soundscape_events;
mod soundscape_levels;
mod thunder_roll;
mod underfoot;
mod wildlife_calls;

pub use automation::{eased_toward, exponential_ramp, linear_ramp};
pub use filter_shape::FilterShape;
pub use listener::{IndoorListener, OutdoorListener, listen_indoors, listen_outdoors};
pub use noise_plan::{
  BURST_END_LEVEL, BURST_Q, BURST_START_RANGE, BURST_TAIL_SECONDS, BURST_TUNE, BURST_TUNE_RANGE,
  BurstPlan, BurstShape, LAYER_EASE_SECONDS, LAYER_Q, LAYER_RATE, LAYER_RATE_RANGE, LayerPlan,
  NOISE_SECONDS, SAMPLE_SPAN, burst_plan, fill_noise, layer_plan, noise_length,
};
pub use sound_scene::SoundScene;
pub use soundscape_events::{
  BIRD_LEVEL, BIRD_WAIT, BIRD_WAIT_RANGE, BIRDS_EARLIER, BIRDS_FROM_DAY, BIRDS_HUSHED_BY_RAIN,
  CALLS_FROM_LIFE, CHORUS_LOUDER, CHORUS_OFTENER, CRACKLE, CRACKLE_LEVEL, CRACKLE_WAIT,
  CRACKLE_WAIT_RANGE, CRICKET_LEVEL, FASTEST_STRIDES, FIRST_CALL_SECONDS, FIRST_CRACKLE_SECONDS,
  FROG_LEVEL, FROG_SHARE, METERS_PER_STRIDE, NIGHT_WAIT, NIGHT_WAIT_RANGE, NO_CALL_SECONDS,
  STEPS_FROM_SPEED, STEPS_PER_STRIDE, Sound, SoundEvents, step_shape,
};
pub use soundscape_levels::{
  DEEP_LEVEL, FIRE_LEVEL, GUST_LEVEL, GUST_RATE, GUST_TUNE, GUST_TUNE_RISE, Layer, LayerFilter,
  LayerLevels, MASTER_LEVEL, METER_SAMPLES, MUTE_EASE_SECONDS, PATTER_LEVEL, PATTER_ON_ROOF,
  RAIN_LEVEL, SHELTERED_SHARE, SURF_LEVEL, SWELL_DEPTH, SWELL_DRIFT_RATE, SWELL_MEAN, SWELL_RATE,
  WIND_CALM, WIND_LEVEL, gust_swing, gust_tune, layer_levels, meter_level, sea_swell,
  weather_share,
};
pub use thunder_roll::{
  THUNDER_ATTACK_SECONDS, THUNDER_CLOSE_SECONDS, THUNDER_END_LEVEL, THUNDER_FADE_SECONDS,
  THUNDER_FILTER, THUNDER_FROM, THUNDER_LEVEL, THUNDER_RATE, THUNDER_SECONDS, THUNDER_START_RANGE,
  THUNDER_TO, ThunderPlan, thunder_level, thunder_plan,
};
pub use underfoot::Underfoot;
pub use wildlife_calls::{
  BIRD_FROM, BIRD_FROM_RANGE, BIRD_GAP, BIRD_GAP_RANGE, BIRD_NOTES, BIRD_NOTES_RANGE, BIRD_PITCH,
  BIRD_PITCH_RANGE, BIRD_SLIDE_SECONDS, BIRD_TO, BIRD_TO_RANGE, BIRD_VOICE, CRICKET_GAP,
  CRICKET_PITCH, CRICKET_PITCH_RANGE, CRICKET_PULSES, CRICKET_VOICE, FROG_GAP, FROG_PITCH,
  FROG_PITCH_RANGE, FROG_PULSES, FROG_PULSES_RANGE, FROG_RISE, FROG_VOICE, PAN_SPAN, Tone, Voice,
  Wave, WildlifeCall, bird_call_plan, cricket_chirp_plan, frog_croak_plan,
};
