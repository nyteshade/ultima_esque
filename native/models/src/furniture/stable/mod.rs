//! The furniture of a stable, one piece per file.

mod hay_rack;
mod stall_partition;
mod tack_pegs;

pub(super) use hay_rack::{hay_rack, hay_rack_extent};
pub(super) use stall_partition::{stall_partition, stall_partition_extent};
pub(super) use tack_pegs::{tack_pegs, tack_pegs_extent};
