//! The terrain chunks on the GPU.
//!
//! - `terrain_renderer.rs`: `TerrainRenderer`, what it holds and how it is made.
//! - `pipelines.rs`: the two pipelines the ground is drawn with, for the picture and for the
//!   shadow maps.
//! - `streaming.rs`: taking in built chunks, ordering more and letting go of the furthest.
//! - `choosing.rs`: which chunks each view draws, and drawing them.
//! - `placed_chunk.rs`: `PlacedChunk`, a built chunk where it stands this frame.
//! - `horizon.rs`: `Horizon`, the whole map's ground at the coarsest level on the GPU.

mod choosing;
mod horizon;
mod pipelines;
mod placed_chunk;
mod streaming;
mod terrain_renderer;

pub(crate) use placed_chunk::PlacedChunk;
pub(crate) use terrain_renderer::TerrainRenderer;
