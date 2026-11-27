//! Levels of detail: how finely a model is built for the distance it is seen from.

mod detail;
mod lod;
mod lod_chain;
mod lod_ladder;
mod lod_rung;
mod modelled;

pub use detail::Detail;
pub use lod::Lod;
pub use lod_chain::LodChain;
pub use lod_ladder::LodLadder;
pub use lod_rung::LodRung;
pub use modelled::Modelled;
