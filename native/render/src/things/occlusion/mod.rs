//! Leaving out of the picture the things the last frame's surfaces hid, on the GPU.
//!
//! - `hi_z.rs` and `hi_z.wgsl`: `HiZ`, the farthest surface over every square of the
//!   picture, at every size.
//! - `seen_from.rs`: `SeenFrom`, the view that picture was drawn from.
//! - `cull_record.rs`: `CullRecord`, one copy the picture may draw.
//! - `occlusion_cull.rs` and `cull.wgsl`: `OcclusionCull`, the test and the draws' counts.

mod cull_record;
mod hi_z;
mod occlusion_cull;
mod seen_from;

pub(crate) use cull_record::CullRecord;
pub(crate) use occlusion_cull::{INDIRECT_WORDS, OcclusionCull};
pub(crate) use seen_from::SeenFrom;
