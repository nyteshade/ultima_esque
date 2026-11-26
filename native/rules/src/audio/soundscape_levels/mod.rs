//! The soundscape's continuous layers: which layers of filtered noise there are and how
//! loud each should be for a scene. Mirrors `renderer/audio/soundscape-levels.js`.
//!
//! - `layer.rs`: [`Layer`], the seven layers in the order they start.
//! - `layer_filter.rs`: [`LayerFilter`], the filter one layer is heard through.
//! - `layer_levels.rs`: [`LayerLevels`], how loud each layer should be, with
//!   [`layer_levels`], [`weather_share`] and [`gust_tune`].
//! - `swing.rs`: [`sea_swell`] and [`gust_swing`], the slow rise and fall of surf and gust.
//! - `meter.rs`: [`meter_level`], how loud the mix is, and the figures of the mix.

mod layer;
mod layer_filter;
mod layer_levels;
mod meter;
mod swing;

pub use layer::Layer;
pub use layer_filter::LayerFilter;
pub use layer_levels::{
  DEEP_LEVEL, FIRE_LEVEL, GUST_LEVEL, GUST_TUNE, GUST_TUNE_RISE, LayerLevels, PATTER_LEVEL,
  PATTER_ON_ROOF, RAIN_LEVEL, SHELTERED_SHARE, SURF_LEVEL, WIND_CALM, WIND_LEVEL, gust_tune,
  layer_levels, weather_share,
};
pub use meter::{MASTER_LEVEL, METER_SAMPLES, MUTE_EASE_SECONDS, meter_level};
pub use swing::{
  GUST_RATE, SWELL_DEPTH, SWELL_DRIFT_RATE, SWELL_MEAN, SWELL_RATE, gust_swing, sea_swell,
};
