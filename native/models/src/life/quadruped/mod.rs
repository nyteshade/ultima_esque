//! Four-footed animals, each species built to its own measures.
//!
//! - `quadruped.rs`: [`quadruped`], [`quadruped_bones_of`] and [`lying_drop`].
//! - `build.rs`: the measures of each species.
//! - `bones.rs`: the bones and where each stands at rest.
//! - `coat.rs`: the paints.
//! - `body.rs`: the barrel and its masses, a hump, a fleece, the tail, a pack.
//! - `legs.rs`: the legs, knee to hoof.
//! - `head.rs`: the neck and head.
//! - `horns.rs`: horns and antlers.

mod body;
mod bones;
mod build;
mod coat;
mod head;
mod horns;
mod legs;
mod quadruped;

pub use quadruped::lying_drop;
pub(crate) use quadruped::{quadruped, quadruped_bones_of};
