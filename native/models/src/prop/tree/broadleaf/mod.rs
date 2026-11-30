//! The broadleaf trees: oak, ash, a rainforest giant and an umbrella thorn. Each is
//! grown from its species' [`habit::Habit`]: a trunk and heavy limbs
//! ([`scaffold`]), a crown grown toward the light ([`colonize`]), thickened by the pipe
//! model and bent by its own weight ([`pipe`]), skinned in bark and hung
//! with leaves ([`foliage`]).

mod acacia;
mod ash;
mod build;
mod chains;
mod colonize;
mod crown_hull;
mod dead;
mod envelope;
mod foliage;
mod grow;
mod habit;
mod hollows;
mod jungle;
mod lianas;
mod node;
mod oak;
mod pipe;
mod scaffold;
mod snag;
mod variety;

pub(super) use build::{BARK_MOTTLE, BARK_SHADE, build};
