//! The grain of each surface a model can have: bark's furrows, stone's speckle, planks,
//! coursed blocks. One gray picture per surface, which multiplies the model's colour and
//! is also its bump, laid over a model by where each point is, in meters. No GPU.
//!
//! - `atlas_patterns.rs`: the six patterns of the browser version's
//!   `renderer/textures/model-atlas.js`.
//! - `more_patterns.rs`: the patterns of the surfaces the browser version drew plain.
//! - `surface_grain.rs`: [`grain_pixel`], [`grain_span`] and the figures of the pictures.
//! - `wood_knot.rs`: a knot in a plank, which the wood pattern lays here and there.

mod atlas_patterns;
mod more_patterns;
mod surface_grain;
mod wood_knot;

pub use surface_grain::{
  GRAIN_CHANNELS, GRAIN_FLAT_SLOPE, GRAIN_RELIEF_METERS, GRAIN_SLOPE_GAIN, GRAIN_TEXELS,
  grain_picture, grain_pixel, grain_span, has_grain,
};
