//! How the fabric's small pieces are set out and built: a sheet to lay things on, the
//! courses stones, boards and flags are laid in, and the closed forms each piece is.

mod blocked;
mod coursing;
mod face;
mod fine_share;
mod grained;
mod laid;
mod loft;
mod outward;
mod pieces_laid;
mod pillow;
mod prism_by;
mod rod;
mod tones;
mod vary;

pub(super) use blocked::Blocked;
pub(super) use coursing::Coursing;
pub(super) use face::Face;
pub(super) use fine_share::fine_share;
pub(super) use grained::Grained;
pub(super) use loft::loft;
pub(super) use outward::outward;
pub(super) use pieces_laid::{is_stand_in, pieces_are_laid};
pub(super) use pillow::{bar_on, box_on, pillow};
pub(super) use prism_by::prism_by;
pub(super) use rod::rod;
pub(super) use tones::Tones;
pub(super) use vary::{between, vary};
