//! Timber: what every woody stem is made of. A stem is a closed tube whose skin stands
//! in and out of round ([`bark_tube`]); a [`Bark`] gives it ridges and a [`Foot`] the
//! flare into its roots; [`add_skin`] skins a whole skeleton; [`cover`] measures what a
//! level of detail covers, so that the one after it can be fitted to it.

mod bark;
mod bark_tube;
mod cover;
mod foot;
mod seen;
mod skin;
mod stand_in;

pub(super) use bark::Bark;
pub(super) use bark_tube::{Spot, add_stem, resampled};
pub(super) use cover::cover;
pub(super) use foot::Foot;
pub(super) use seen::seen_colour;
pub(super) use skin::{SUNK, Skin, add_bole, add_skin, full_ball, full_width};
pub(super) use stand_in::{light_as_leaves, mean_colour};
