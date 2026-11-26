//! The rings the avatar itself leaves on the water. Mirrors `renderer/swimmer-rings.js`.
//!
//! - `swimmer.rs`: [`Swimmer`], what the rule needs to know of the avatar, and
//!   [`is_wading`], whether it disturbs the surface.
//! - `swimmer_rings.rs`: [`SwimmerRings`], one ring with every stroke and a burst when the
//!   surface is broken.

mod swimmer;
mod swimmer_rings;

pub use swimmer::{Swimmer, WADING_FROM, is_wading};
pub use swimmer_rings::{
  MOVING_FROM, SPLASH_SIZES, STROKE_SIZE, STROKES_MOVING, STROKES_TREADING, SwimmerRings,
  TREADING_SIZE,
};
