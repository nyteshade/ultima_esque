//! The furniture of a tap room, one piece per file.

mod bar_counter;
mod cask_stillage;
mod settle;

pub(super) use bar_counter::{bar_counter, bar_counter_extent};
pub(super) use cask_stillage::{cask_stillage, cask_stillage_extent};
pub(super) use settle::{settle, settle_extent};
