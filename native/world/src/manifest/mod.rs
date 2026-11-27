//! The world manifest, `manifest.json`: the index of one precomputed world. Its shape is
//! `metadata/schema/world-manifest.schema.json`, and `tools/precompute/writer.mjs`
//! writes it. `check.rs` holds what its sizes must be before a rule may be handed it.

mod bridge;
mod bridge_axis;
mod build_inputs;
mod check;
mod facing;
mod file_entry;
mod gate;
mod hex_color;
mod landmark;
mod manifest;
mod prop_chunk;
mod speed_class;
mod terrain;
mod water_surface;
mod world_files;
mod wrap_axes;

pub use bridge::Bridge;
pub use bridge_axis::BridgeAxis;
pub use build_inputs::BuildInputs;
pub use facing::Facing;
pub use file_entry::FileEntry;
pub use gate::Gate;
pub use landmark::Landmark;
pub use manifest::{Manifest, WORLD_FORMAT, WORLD_VERSION};
pub use prop_chunk::PropChunk;
pub use speed_class::SpeedClass;
pub use terrain::Terrain;
pub use water_surface::WaterSurface;
pub use world_files::WorldFiles;
pub use wrap_axes::WrapAxes;
