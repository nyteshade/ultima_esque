//! The sun's shadows: four maps of the ground as the sun sees it, each three times the
//! width of the one before, all centred on what the camera looks at.
//!
//! - `shadow_reach.rs`: [`shadow_reach`], how far round that point shadows are drawn.
//! - `shadow_cascade.rs`: [`ShadowCascade`], the ground one map covers, fitted so its
//!   texels stay still on the ground as the camera moves.
//! - `shadow_cascades.rs`: [`shadow_cascades`], the four of one frame.
//! - `ground_span.rs`: [`GroundSpan`], the lowest and highest things that cast or take a
//!   shadow.
//! - `shadow_maps.rs`: `ShadowMaps`, the maps on the GPU.
//! - `caster.wgsl`: what a shader that draws into a map is told.

mod ground_span;
mod shadow_cascade;
mod shadow_cascades;
mod shadow_maps;
mod shadow_reach;

pub use ground_span::GroundSpan;
pub use shadow_cascade::ShadowCascade;
pub use shadow_cascades::{CASCADE_COUNT, CASCADE_RATIO, shadow_cascades};
pub(crate) use shadow_maps::{CASTER_WGSL, ShadowMaps};
pub use shadow_reach::shadow_reach;
