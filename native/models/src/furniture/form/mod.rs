//! The forms furniture is shaped from beyond boxes and lathe work: rounded bodies lofted
//! through rings, pads with a shaped top, cloth hung in folds and the smooth outline of
//! a turning.

mod draped;
mod faced_out;
mod loft;
mod pad;
mod ring;
mod rounded_block;
mod smoothed;
mod woven;

pub(super) use draped::draped;
pub(super) use faced_out::faced_out;
pub(super) use loft::{loft, rounded};
pub(super) use pad::pad;
pub(super) use ring::Ring;
pub(super) use rounded_block::rounded_block;
pub(super) use smoothed::smoothed;
pub(super) use woven::woven;
