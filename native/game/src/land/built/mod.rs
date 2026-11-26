//! What the land builds for itself, where the models crate has no model for it: each is
//! a few boxes, built at any level of detail as every other model is.
//!
//! - `wall_stretch.rs`: [`WallStretch`], one straight stretch of a settlement's wall.
//! - `plinth.rs`: [`Plinth`], the stone base under a building on a slope.
//! - `door_steps.rs`: [`DoorSteps`], the steps from a door down to lower ground.
//! - `bridge_deck.rs`: [`BridgeDeck`], the timber deck of a bridge.

mod bridge_deck;
mod door_steps;
mod plinth;
mod wall_stretch;

pub use bridge_deck::BridgeDeck;
pub use door_steps::DoorSteps;
pub use plinth::Plinth;
pub use wall_stretch::WallStretch;
