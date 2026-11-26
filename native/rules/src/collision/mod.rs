//! Where the avatar can stand and how a step slides along what blocks it. Mirrors
//! `renderer/collision.js` and `renderer/prop-colliders.js`.
//!
//! - `collision.rs`: [`Collision`], what stands in the way in one world, and `blocked`.
//! - `step.rs`: `Collision::step`, one stride, sliding along whatever blocks it.
//! - `footing_at.rs`: `Collision::footing_at` and `ground_at`, what there is to stand on
//!   and its height.
//! - `footing.rs`: [`Footing`], what there is to stand on at a point.
//! - `surface.rs`: [`Surface`], what is underfoot: the ground, a floe or a deck.
//! - `sidesteps.rs`: [`SIDESTEPS`], the turns tried when the way ahead is blocked.
//! - `prop_colliders.rs`: [`PropColliders`], the trees and boulders that are solid.

mod collision;
mod footing;
mod footing_at;
mod prop_colliders;
mod sidesteps;
mod step;
mod surface;

pub use collision::Collision;
pub use footing::Footing;
pub use prop_colliders::PropColliders;
pub use sidesteps::SIDESTEPS;
pub use surface::Surface;
