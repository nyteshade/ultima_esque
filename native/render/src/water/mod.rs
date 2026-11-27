//! The water: the surface of the sea and the rivers, a diver's bubbles, the rings a
//! swimmer leaves, and what the ground's shader shares with them. What the water does is
//! answered by `rules::water_surface`, `rules::sea_ice`, `rules::shore` and
//! `rules::textures`; this only draws it.
//!
//! - `sea_figures.rs`: [`SeaFigures`], the sea of one world as plain numbers, and where its
//!   patterns stand at a moment.
//! - `water_mesh.rs`: [`WaterMesh`], the flat grid the surface is drawn as.
//! - `bubble_mesh.rs`: [`BubbleMesh`], the ball a bubble is drawn as.
//! - `ring_mesh.rs`: [`RingMesh`], the band a ring is drawn as.
//! - `bubble_instance.rs`: [`BubbleInstance`], one bubble of a frame.
//! - `ring_instance.rs`: [`RingInstance`], one ring of a frame.
//! - `mip_chain.rs`: [`mip_chain`], the smaller copies of a painted texture.
//! - `painted_texture.rs`: `painted_texture`, a painted texture and its copies on the GPU.
//! - `sea_values.rs`: `SeaValues`, what the shaders are told of the sea each frame.
//! - `sea_group.rs` and `sea.wgsl`: `SeaGroup`, those values and the three painted textures,
//!   which the ground's shader reads as well as the water's, and where the surface stands
//!   at a place (`sea_surface_at`), which the ground's foam and the rings ask as well.
//! - `sea_constants.rs`: `sea_constants`, the fixed figures of where the surface stands,
//!   which every shader that includes `sea.wgsl` reads.
//! - `water_constants.rs`: `water_constants`, `ring_constants` and `bubble_constants`, the
//!   other fixed figures of `rules` as the water's shaders read them.
//! - `instance_buffer.rs`: `InstanceBuffer`, a frame's rings or bubbles on the GPU (the
//!   gates' ovals are kept in one too).
//! - `water_renderer/`, `water.wgsl`, `bubbles.wgsl` and `rings.wgsl`: `WaterRenderer`, the
//!   pass that draws all three.

mod bubble_instance;
mod bubble_mesh;
mod instance_buffer;
mod mip_chain;
mod painted_texture;
mod ring_instance;
mod ring_mesh;
mod sea_constants;
mod sea_figures;
mod sea_group;
mod sea_values;
mod water_constants;
mod water_mesh;
mod water_renderer;

pub use bubble_instance::BubbleInstance;
pub use bubble_mesh::BubbleMesh;
pub(crate) use instance_buffer::InstanceBuffer;
pub use mip_chain::mip_chain;
pub(crate) use painted_texture::painted_texture;
pub use ring_instance::RingInstance;
pub use ring_mesh::RingMesh;
pub(crate) use sea_constants::sea_constants;
pub use sea_figures::SeaFigures;
pub(crate) use sea_group::{SEA_WGSL, SeaGroup};
pub use water_mesh::WaterMesh;
pub(crate) use water_renderer::{MeshBuffers, WaterRenderer};
