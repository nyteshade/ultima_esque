//! The travellers on the roads: where one appears and what they wear, how they follow a
//! road, stop when hailed, camp at nightfall and sleep by a fire, how a pack mule follows
//! on its lead, and when a traveller is gone. Mirrors `renderer/people/road-walkers.js`,
//! which `travellers.js` draws.
//!
//! - `look.rs`: [`CLOAKS`], [`HOSE`] and [`HAIR`], the colours travellers wear.
//! - `walker.rs`: [`Walker`], one traveller, with their [`Mule`] and their [`Fire`].
//! - `road_walkers.rs`: [`RoadWalkers`], the travellers near the avatar.
//! - `step.rs`: how one traveller and their mule live through a frame.

mod look;
mod road_walkers;
mod step;
mod walker;

pub use look::{CLOAKS, HAIR, HOSE};
pub use road_walkers::{CAMPERS, COMPANY, RoadWalkers};
pub use step::{ASLEEP_LEAN, ASLEEP_LIFT};
pub use walker::{Fire, Mule, Walker};
