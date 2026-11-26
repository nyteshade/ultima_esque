//! The solid forms a figure is built from, as triangles. Plain data: no GPU.
//!
//! - `solid.rs`: [`Solid`], a closed surface as points, normals and triangles, and
//!   `Solid::of`, the solid of a shape.
//! - `lathe.rs`: `lathe`, a surface turned about the vertical axis from a profile.
//! - `capsule.rs`, `cylinder.rs`, `sphere.rs`, `cuboid.rs`: one form each.

mod capsule;
mod cuboid;
mod cylinder;
mod lathe;
mod solid;
mod sphere;

pub use solid::Solid;
