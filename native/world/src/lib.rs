//! Reads the world file that `tools/precompute` writes and answers questions about it.
//!
//! Every rule here is a port of a JavaScript module in `shared/`, and each file names the
//! module it mirrors. The ports use the same number types and the same order of
//! operations as the JavaScript, so their answers have the same bits; the tests in
//! `tests/js_parity/` hold them to that against fixtures written by `tools/fixtures/`.

pub mod checksum;
pub mod grid;
mod grid_axis;
pub mod js_number;
mod manifest;
pub mod noise;
mod prop_record;
pub mod rng;
mod world;
mod world_error;
mod world_sampler;
pub mod wrap;

pub use grid_axis::GridAxis;
pub use manifest::{
  Bridge, BridgeAxis, BuildInputs, Facing, FileEntry, Gate, Landmark, Manifest, PropChunk,
  SpeedClass, Terrain, WORLD_FORMAT, WORLD_VERSION, WaterSurface, WorldFiles, WrapAxes,
};
pub use prop_record::{MAX_PROP_SCALE, PROP_RECORD_BYTES, PropRecord};
pub use world::{MATERIALS_PER_VERTEX, World};
pub use world_error::WorldError;
pub use world_sampler::WorldSampler;
