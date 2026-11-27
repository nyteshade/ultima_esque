//! Levels of detail: how finely a model is built for the distance it is seen from.

mod detail;
mod lod;
mod lod_chain;
mod lod_ladder;
mod lod_rung;
mod modelled;

pub use detail::{Detail, FIELD_OF_VIEW_DEGREES, SCREEN_PIXELS_TALL};
pub use lod::Lod;
pub(crate) use lod_chain::HALF_STEP;
pub use lod_chain::LodChain;
pub use lod_ladder::LodLadder;
pub use lod_rung::LodRung;
pub use modelled::Modelled;
