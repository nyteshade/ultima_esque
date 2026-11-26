//! The people a plan puts in a place, and how they keep their day. Mirrors
//! `renderer/interiors/resident-days.js`.

mod resident_day;
mod resident_days;

pub use resident_day::ResidentDay;
pub use resident_days::{BED_TOP, ResidentDays};
