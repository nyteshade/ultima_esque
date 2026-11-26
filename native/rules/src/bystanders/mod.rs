//! The people who stand about the open world at their work, so the avatar can speak to
//! them: farmhands, anglers, lighthouse keepers and millers, and the scarecrow that
//! shares the fields. Mirrors `renderer/bystanders.js`, one rule to a file.

mod angler_of;
mod bystander;
mod bystanders;
mod farmhands_of;
mod fields;
mod lightkeeper_of;
mod miller_of;
mod pier_frame;
mod scarecrow_of;
mod trade;

pub use angler_of::angler_of;
pub use bystander::Bystander;
pub use bystanders::Bystanders;
pub use farmhands_of::farmhands_of;
pub use lightkeeper_of::lightkeeper_of;
pub use miller_of::miller_of;
pub use scarecrow_of::{Scarecrow, scarecrow_of};
pub use trade::Trade;
