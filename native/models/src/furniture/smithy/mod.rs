//! The furniture of a smithy, one piece per file.

mod anvil;
mod bellows;
mod forge;
mod quench_trough;
mod tool_rack;

pub(super) use anvil::{anvil, anvil_extent};
pub(super) use bellows::{bellows, bellows_extent};
pub(super) use forge::{forge, forge_extent};
pub(super) use quench_trough::{quench_trough, quench_trough_extent};
pub(super) use tool_rack::{tool_rack, tool_rack_extent};
