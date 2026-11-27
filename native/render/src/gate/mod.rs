//! The gates that stand at the waystones by night: an upright oval of light in each stone's
//! ring, added to the picture. Which gates are open, where each stands, how bright it is
//! and what colour is answered by `rules::waystone_gates`; this only draws them.
//!
//! - `gate_oval.rs`: [`GateOval`], one gate as a frame is told of it.
//! - `oval_mesh.rs`: [`OvalMesh`], the flat disc each oval is drawn as.
//! - `gate_instance.rs`: [`GateInstance`], one oval of a frame as the GPU stores it.
//! - `gate_renderer.rs` and `gates.wgsl`: `GateRenderer`, which draws them.

mod gate_instance;
mod gate_oval;
mod gate_renderer;
mod oval_mesh;

pub use gate_instance::GateInstance;
pub use gate_oval::GateOval;
pub(crate) use gate_renderer::GateRenderer;
pub use oval_mesh::OvalMesh;
