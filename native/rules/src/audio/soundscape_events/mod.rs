//! The soundscape's short sounds: when a footstep falls, when a bird, a cricket or a frog
//! calls and when the fire crackles, each worked out in full. Mirrors
//! `renderer/audio/soundscape-events.js`.
//!
//! - `sound.rs`: [`Sound`], one short sound to play.
//! - `step_shape.rs`: [`step_shape`], how each surface sounds underfoot.
//! - `sound_events.rs`: [`SoundEvents`], the timing of them all.

mod sound;
mod sound_events;
mod step_shape;

pub use sound::Sound;
pub use sound_events::{
  BIRD_LEVEL, BIRD_WAIT, BIRD_WAIT_RANGE, BIRDS_EARLIER, BIRDS_FROM_DAY, BIRDS_HUSHED_BY_RAIN,
  CALLS_FROM_LIFE, CHORUS_LOUDER, CHORUS_OFTENER, CRACKLE, CRACKLE_LEVEL, CRACKLE_WAIT,
  CRACKLE_WAIT_RANGE, CRICKET_LEVEL, FASTEST_STRIDES, FIRST_CALL_SECONDS, FIRST_CRACKLE_SECONDS,
  FROG_LEVEL, FROG_SHARE, METERS_PER_STRIDE, NIGHT_WAIT, NIGHT_WAIT_RANGE, NO_CALL_SECONDS,
  STEPS_FROM_SPEED, STEPS_PER_STRIDE, SoundEvents,
};
pub use step_shape::step_shape;
