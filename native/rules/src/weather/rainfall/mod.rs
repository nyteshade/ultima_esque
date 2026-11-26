//! Rain, snow and blown dust: what falls, how much of it, where each drop is and how it
//! moves. Mirrors `renderer/weather/rainfall.js`.
//!
//! - `fall_kind.rs`: [`FallKind`], the three things that fall, and [`FallLook`], how each
//!   looks and moves.
//! - `falling.rs`: [`what_falls`], [`drop_count`] and [`streak_lean`], what the weather
//!   and the camera ask of the drops.
//! - `rainfall.rs`: [`Rainfall`], every drop in its box round the eye.

mod fall_kind;
mod falling;
mod rainfall;

pub use fall_kind::{FallKind, FallLook};
pub use falling::{
  DROP_COUNT, DUST_SHOWS_FROM, Falling, STREAK_LEAN, drop_count, streak_lean, what_falls,
};
pub use rainfall::{
  DROP_SEED, FALL_BELOW_EYE, FALL_HEIGHT, FALL_REACH, FULL_SIZE_FROM, Rainfall, ShownDrop,
  WIND_SLANT,
};
