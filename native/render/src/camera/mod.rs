//! Where the picture is taken from.
//!
//! - `camera.rs`: [`Camera`], a position and a direction of view.
//! - `frustum.rs`: [`Frustum`], the part of the world a camera sees, for leaving out the rest.

mod camera;
mod frustum;

pub use camera::Camera;
pub(crate) use camera::NEAR_METERS;
pub use frustum::Frustum;
