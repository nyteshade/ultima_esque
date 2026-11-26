//! What is abroad in the open world at a moment: how willing the rabbits, the bats and
//! the insects are to be out, when breath shows and dust rises, and where fish rise and
//! rain pocks the water. Mirrors `renderer/outdoor-life-rule.js`, by which
//! `renderer/outdoor-life.js` hands each creature what it needs every frame.
//!
//! - `abroad.rs`: how willing each creature is to be out, and what the avatar's breath
//!   and dust are told.
//! - `fish_rises.rs`: [`FishRises`], when and where a fish rises, and [`fish_can_rise`].
//! - `rain_rings.rs`: [`RainRings`], the rings rain leaves on water.

mod abroad;
mod fish_rises;
mod rain_rings;

pub use abroad::{
  BAT_COUNTRY, BATS_OVERHEAD, HEAD_ABOVE_FEET, MOUTH_ABOVE_FOCUS, WAKE_SIZE, bats_out,
  breath_effort, breath_shows, dust_dryness, insect_country, insects_calm, leaf_country, on_foot,
  rabbits_out, runner_speed,
};
pub use fish_rises::{FishRises, RISE_RINGS, fish_can_rise};
pub use rain_rings::{DropRing, Rain, RainRings};
