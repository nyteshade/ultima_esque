//! Deadwood on the ground: the stump of a felled tree and a log left lying, each with
//! the cut the saw made ([`cut_face`]), its bark, its moss and its rot.

mod cut_face;
mod log;
mod stump;

pub(super) use log::build as build_log;
pub(super) use stump::build as build_stump;
