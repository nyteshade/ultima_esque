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
mod cactus_stem;
mod coral_branch;
mod coral_dome;
mod dice;
mod ember_rock;
mod fern;
mod fern_frond;
mod glow_band;
mod ground;
mod haystack;
mod haystack_straw;
mod kelp;
mod kelp_blade;
mod kelp_holdfast;
mod leaves;
mod mix;
mod parted;
mod parts;
mod reed;
mod rock;
mod rock_look;
mod shrub;
mod shrub_look;
mod shrub_mass;
mod shrub_wood;
mod stalk_look;
mod stalks;
mod stone;
mod stone_ball;
mod stone_paint;
mod thinning;
mod tuft;
mod tuft_look;
mod wheat;

pub(super) use ground::{build, size};
