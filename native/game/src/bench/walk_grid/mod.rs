//! The places of a town a walker can stand, and the ways between them.
//!
//! - `walk_grid.rs`: `WalkGrid`, the places and how much room each has.
//! - `ways.rs`: the way between two places that keeps to the middle of the street, and
//!   the fewest straight stretches that follow it.

mod walk_grid;
mod ways;

pub(crate) use walk_grid::{STEP_METERS, WalkGrid};
