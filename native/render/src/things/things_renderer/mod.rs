//! Things on the land on the GPU.
//!
//! - `things_renderer.rs`: `ThingsRenderer`, what it holds.
//! - `keeping.rs`: how chunks' things come and go, their models uploaded a few a frame.
//! - `pipelines.rs`: `ThingPipelines`, the four pipelines things are drawn with.
//! - `choosing.rs`: which things each view draws this frame, and at which level of detail.
//! - `bucket.rs`: `Buckets`, the copies of each model at each level a view draws.
//! - `sending.rs`: sending what was chosen to the GPU, ready to be culled.
//! - `drawing.rs`: drawing what was chosen.
//! - `kept.rs`: what culling left of the picture's things, read back for a bench.

mod bucket;
mod choosing;
mod drawing;
mod keeping;
mod kept;
mod pipelines;
mod sending;
mod things_renderer;

pub(crate) use choosing::ThingsView;
pub(crate) use things_renderer::ThingsRenderer;
