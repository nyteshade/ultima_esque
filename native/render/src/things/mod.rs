//! Things on the land: trees, rocks, buildings, anything with a model. Every model is
//! uploaded once and every copy is drawn by instance, at a level of detail chosen by its
//! size on screen.
//!
//! - `placed_thing.rs`: [`ModelId`], [`PlacedThing`], [`ChunkThings`], [`LooseThing`] and
//!   [`ThingSource`]: what stands where, as whoever knows the world hands it over.
//! - `thing_vertex.rs`: [`ThingVertex`], one corner of a model as the GPU stores it.
//! - `thing_instance.rs`: [`ThingInstance`], one copy of a model as the GPU stores it.
//! - `thing_levels.rs`: [`ThingLevels`], [`LevelFade`] and [`LevelDraw`]: which level of
//!   detail a thing is drawn with and how it changes from one to the next. No GPU.
//! - `surface_grain/`: [`grain_pixel`], [`grain_picture`], [`grain_span`]: the grain of each
//!   surface a model can have, as gray pictures. No GPU. `grain_group.rs`: `GrainGroup`, the
//!   pictures on the GPU; `things_grain.wgsl`: laying them on a model with no texture
//!   coordinates.
//! - `model_store.rs`: `ModelStore`, every model's meshes on the GPU.
//! - `things_constants.rs`: the figures the shaders read.
//! - `things_renderer/`, `things_shared.wgsl`, `things.wgsl` and `things_shadow.wgsl`:
//!   `ThingsRenderer`, the things on the GPU, drawn into the picture and the shadow maps.

mod grain_group;
mod model_store;
mod placed_thing;
mod surface_grain;
mod thing_instance;
mod thing_levels;
mod thing_vertex;
mod things_constants;
mod things_renderer;

pub use placed_thing::{ChunkThings, LooseThing, ModelId, PlacedThing, ThingSource};
pub use surface_grain::{
  GRAIN_CHANNELS, GRAIN_FLAT_SLOPE, GRAIN_RELIEF_METERS, GRAIN_SLOPE_GAIN, GRAIN_TEXELS,
  grain_picture, grain_pixel, grain_span, has_grain,
};
pub use thing_instance::ThingInstance;
pub use thing_levels::{
  GONE_BELOW_PIXELS, LEVEL_FADE_SECONDS, LevelDraw, LevelFade, THING_LEVELS, ThingLevels,
  WHOLE_FROM_PIXELS,
};
pub use thing_vertex::ThingVertex;
pub(crate) use things_constants::{FLUTTER_RATE, HEAVE_RATE};
pub(crate) use things_renderer::{ThingsRenderer, ThingsView};
