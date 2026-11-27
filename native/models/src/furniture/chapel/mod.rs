//! The furniture of a chapel, one piece per file.

mod font;
mod lectern;
mod pew;

pub(super) use font::{font, font_extent};
pub(super) use lectern::{lectern, lectern_extent};
pub(super) use pew::{pew, pew_extent};
