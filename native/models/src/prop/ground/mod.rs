//! The small props: shrubs, ferns, tufts of grass, reeds, wheat, cacti, corals, kelp,
//! rocks and haystacks. One kind per file; `ground.rs` says which species is which.
//!
//! Shared by the kinds: `dice` (the seeded draws), `parts` (pieces gathered, then sized
//! and painted), `arc` and `blade` (the curve and the sheet of anything grass-like),
//! `thinning` (how a clump thins with distance), `leaves`, and `stone` with
//! `stone_paint` (the shape and the colours of anything rock).

mod arc;
mod blade;
mod cactus;
mod coral_branch;
mod coral_dome;
mod dice;
mod ember_rock;
mod fern;
mod ground;
mod haystack;
mod kelp;
mod leaves;
mod parts;
mod reed;
mod rock;
mod shrub;
mod stalks;
mod stone;
mod stone_paint;
mod thinning;
mod tuft;
mod wheat;

pub(super) use ground::{build, size};
