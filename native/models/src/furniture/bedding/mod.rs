//! What a bed is made up with: a stuffed tick, a blanket and a pillow, one per file.

mod blanket;
mod pillow;
mod tick;

pub(super) use blanket::blanket;
pub(super) use pillow::pillow;
pub(super) use tick::{tick, tick_top};
