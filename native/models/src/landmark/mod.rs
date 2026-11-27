//! Landmarks that are not buildings: standing stones, markers, ruins, a cave's mouth,
//! and the moving parts of the mill and the lighthouse.

pub(crate) mod cargo;
mod cave_mouth;
pub(crate) mod kit;
mod menhir;
mod mill_sails;
mod monument;
pub(crate) mod palette;
mod pier;
mod rowing_boat;
mod ruins;
pub(crate) mod sack;
mod scarecrow;
mod shrine;
mod shrine_offering;
mod signpost;
mod waystone;

pub use monument::{MILL_SAIL_LENGTH, Monument};
