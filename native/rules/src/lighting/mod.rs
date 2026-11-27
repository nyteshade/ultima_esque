//! The sun's and the sky's light, and the ground the sun's shadows cover. Mirrors
//! `renderer/lighting.js`.
//!
//! - `lights.rs`: [`Lights`], the two lights as `setLight` sets them.
//! - `shadow_cover.rs`: [`ShadowCover`], the shadowed square as `update` sizes it.

mod lights;
mod shadow_cover;

pub use lights::Lights;
pub(crate) use lights::{SKY_GAIN, SUN_INTENSITY};
pub use shadow_cover::ShadowCover;
