//! The furniture of a store room, a mill and a guard room, one piece per file.

mod armour_stand;
mod grain_bin;
mod sack_stack;
mod windlass;

pub(super) use armour_stand::{armour_stand, armour_stand_extent};
pub(super) use grain_bin::{grain_bin, grain_bin_extent};
pub(super) use sack_stack::{sack_stack, sack_stack_extent};
pub(super) use windlass::{windlass, windlass_extent};
