//! The plain rules of the water's surface: how large it is drawn, how it rises and
//! falls, and what the weather does to it. Mirrors `renderer/water-surface.js`.
//!
//! - `swell.rs`: [`SwellWave`], [`swell_waves`], [`swell_at`], [`swell_most`] and
//!   [`sea_rise_at`], the slow rise and fall of the surface with the tide under it.
//! - `surface.rs`: [`sea_surface_at`], where the surface is drawn: what floats in it asks.
//! - `sea.rs`: [`Sea`], the sea of a world at one moment.
//! - `water_grid.rs`: [`WaterGrid`], the grid the surface is drawn as.
//! - `wave_pattern.rs`: [`wave_tile`] and [`wave_offset`], the small waves that catch the
//!   light.
//! - `surface_state.rs`: [`SurfaceState`], what rain and wind do to the surface.
//! - `water_look.rs`: the figures of the water's colour, which its shader takes from here.

mod sea;
mod surface;
mod surface_state;
mod swell;
mod water_grid;
mod water_look;
mod wave_pattern;

pub use sea::Sea;
pub use surface::sea_surface_at;
pub use surface_state::{
  CHOP_FROM, CHOP_RANGE, SHEEN, SHEEN_IN_RAIN, SurfaceState, WAVE_STRENGTH, WAVE_STRENGTH_IN_RAIN,
};
pub use swell::{SWELL, SWELL_HEIGHT, SwellWave, sea_rise_at, swell_at, swell_most, swell_waves};
pub use water_grid::{WATER_CELLS, WATER_SPAN_MOST, WATER_SPAN_SHARE, WaterGrid};
pub use water_look::{
  CLEARER_STRAIGHT_DOWN, DEFAULT_COLOR, DEFAULT_OPACITY, GLANCE_POWER, ICE_COLOR, ICE_ROUGHNESS,
  OPACITY_AT_A_GLANCE, SKY_SHARE,
};
pub use wave_pattern::{WAVE_DRIFT, WAVE_TILE, wave_offset, wave_tile};
