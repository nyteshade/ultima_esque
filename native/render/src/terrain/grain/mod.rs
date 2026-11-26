//! The grain the ground is drawn with: the textures that give it texture between its
//! vertices, as `renderer/terrain/ground-material.js` lays them over each chunk.
//!
//! The three painters here mirror closures of `renderer/textures/noise-textures.js` that
//! `rules::textures` does not hold yet (it holds the grass's grain, `ground_detail_pixel`).
//! They belong there, beside it and held to the JavaScript by fixtures, which first needs
//! each closure made a function the fixture writer can call.
//!
//! - `gray_byte.rs`: `gray_byte`, a share of full brightness as the byte a canvas stores.
//! - `rock_grain.rs`: [`rock_grain_pixel`], strata, cracks and grit.
//! - `sand_grain.rs`: [`sand_grain_pixel`], wind ripples and fine grain.
//! - `soil_grain.rs`: [`soil_grain_pixel`], clods and litter.
//! - `detail_map.rs`: [`detail_map`], the grass's grain with its slopes and the sand's
//!   grain, in one map for one lookup.
//! - `grain_spans.rs`: [`GrainSpans`], how large each grain is laid on a map.
//! - `grain_constants.rs`: `grain_constants`, the figures terrain.wgsl reads.
//! - `grain_group.rs`: `GrainGroup`, the three maps on the GPU.

mod detail_map;
mod grain_constants;
mod grain_group;
mod grain_spans;
mod gray_byte;
mod rock_grain;
mod sand_grain;
mod soil_grain;

pub use detail_map::{
  DETAIL_MAP_CHANNELS, DETAIL_MAP_TEXELS, SLOPE_GAIN, SLOPE_ZERO, detail_map, slope_byte,
};
pub(crate) use grain_constants::grain_constants;
pub(crate) use grain_group::GrainGroup;
pub use grain_spans::GrainSpans;
pub use rock_grain::{ROCK_GRAIN_TEXELS, rock_grain_pixel};
pub use sand_grain::{SAND_GRAIN_TEXELS, sand_grain_pixel};
pub use soil_grain::{SOIL_GRAIN_TEXELS, soil_grain_pixel};
