//! Living things: people, animals, birds and fish, each model of each kind uploaded once
//! and every one of it drawn by instance with its own bones, dyes and pieces, at the step
//! of detail its size on screen calls for. A person has one model for each hair style;
//! every other kind has one model.
//!
//! - `living.rs`: [`Living`] and [`LivingPose`], one living thing as a frame draws it.
//! - `bone_turn.rs`: [`BoneTurn`], how one bone is turned.
//! - `bone_matrices.rs`: [`bone_matrices`], where a pose puts each bone;
//!   `rest_matrices.rs`: [`rest_matrices`], the same for corners given at rest.
//! - `life_gpu_vertex.rs`: [`LifeGpuVertex`], a corner as the vertex buffer holds it.
//! - `life_instance.rs`: one drawn thing as the instance buffer holds it.
//! - `life_store.rs`: every model of every kind, uploaded once.
//! - `life_pipelines.rs`, `life.wgsl`, `life_shadow.wgsl`, `life_shared.wgsl`: the
//!   pipelines and shaders.
//! - `life_renderer.rs`: `LifeRenderer`, which chooses, poses and draws them.

mod bone_matrices;
mod bone_turn;
mod life_gpu_vertex;
mod life_instance;
mod life_pipelines;
mod life_renderer;
mod life_store;
mod living;
mod rest_matrices;

pub use bone_matrices::bone_matrices;
pub use bone_turn::BoneTurn;
pub use life_gpu_vertex::LifeGpuVertex;
pub(crate) use life_renderer::LifeRenderer;
pub use living::{Living, LivingPose};
pub use rest_matrices::rest_matrices;
