//! What stands in one chunk besides its props: where each landmark is and how it is
//! built, where its chimneys smoke, where a village's mill and its miller stand, where
//! the bridges lie, and how the smoke and the sails keep time. Mirrors
//! `renderer/chunk-fixture-sites.js`, one rule to a file.

mod bridge_sites;
mod chimneys_of;
mod landmark_sites;
mod miller;
mod sails_turned;
mod smoke_strength;

pub use bridge_sites::{BridgeSite, bridge_sites};
pub use chimneys_of::chimneys_of;
pub use landmark_sites::{LandmarkSite, MILL_SINK, landmark_sites};
pub use miller::{MILLER_LOOK, MILLER_TURN};
pub use sails_turned::{SAILS_START_SPREAD, sails_turned};
pub use smoke_strength::smoke_strength;
