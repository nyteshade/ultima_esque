//! `GrassRenderer`, the cells of ground cover on the GPU.
//!
//! - `grass_renderer.rs`: the struct and how it is made.
//! - `pipelines.rs`: `GrassPipeline`, the one pipeline and what it is told each frame.
//! - `streaming.rs`: taking in built cells, ordering more and letting go of the furthest.
//! - `choosing.rs`: choosing the cells a frame draws and how many clumps of each.
//! - `drawing.rs`: drawing them.

mod choosing;
mod drawing;
mod grass_renderer;
mod pipelines;
mod streaming;

pub(crate) use choosing::GrassView;
pub(crate) use grass_renderer::GrassRenderer;
