//! The built Meridian world, loaded once for all the tests.

use std::path::Path;
use std::sync::{Arc, LazyLock};

use world::World;

/// Folder of the built Meridian world, from this crate's folder (`native/game`). Same folder
/// as `output` in `metadata/config/world.meridian.json`.
const MERIDIAN_DIR: &str = "../../build/worlds/meridian";

/// The loaded world. Loading verifies its checksums, so every test reads the real data.
static MERIDIAN: LazyLock<Arc<World>> = LazyLock::new(|| {
  Arc::new(World::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(MERIDIAN_DIR)).unwrap())
});

/// The Meridian world, as something a player or a bench can share: its sizes are in its
/// manifest (`places.rs` reads them), never written down here.
pub(crate) fn meridian() -> Arc<World> {
  Arc::clone(&MERIDIAN)
}
