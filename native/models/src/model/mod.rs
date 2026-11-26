//! A finished model: its meshes and the plain facts the game needs about it.

mod collider;
mod marker;
mod model;
mod moving_part;

pub use collider::{Collider, ColliderShape};
pub use marker::{Marker, MarkerKind};
pub use model::Model;
pub use moving_part::{Motion, MovingPart};
