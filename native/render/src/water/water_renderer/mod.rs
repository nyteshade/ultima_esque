//! The water on the GPU.
//!
//! - `water_renderer.rs`: `WaterRenderer`, what it holds, how each frame is got ready and
//!   how it is drawn.
//! - `pipelines.rs`: the three pipelines of the water's pass, for the surface, the bubbles
//!   and the rings.
//! - `mesh_buffers.rs`: `MeshBuffers`, one mesh's corners and triangles on the GPU.

mod mesh_buffers;
mod pipelines;
mod water_renderer;

pub(crate) use mesh_buffers::MeshBuffers;
pub(crate) use water_renderer::WaterRenderer;
