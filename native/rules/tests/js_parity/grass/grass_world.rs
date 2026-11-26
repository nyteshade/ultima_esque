//! The worlds the grass fixture is run over: the made-up world's ground, with the
//! materials and terrain colours of `tools/fixtures/ground-world.mjs`, which `grass.json`
//! carries; and the small world of `tools/fixtures/tall-world.mjs`, taller than it is
//! wide, which it carries whole.

use super::super::support::{MadeUpWorld, blank_manifest, terrain};
use fixture_support::{Fixture, Grids, JsValue};
use world::{Manifest, Terrain, World};

/// The terrains a fixture's world lists, each with its colour.
fn terrains(carried: &JsValue) -> Vec<Terrain> {
  carried
    .field("terrains")
    .list()
    .iter()
    .map(|entry| terrain(entry.field("id").text(), entry.field("color").text()))
    .collect()
}

/// A world of which only the materials and the manifest are filled in: all `GrassCover`
/// reads of one.
fn materials_of(carried: &JsValue, manifest: Manifest) -> World {
  let bytes = |name: &str| {
    carried
      .field(name)
      .list()
      .iter()
      .map(JsValue::byte)
      .collect()
  };

  World {
    manifest,
    heights: Vec::new(),
    material_ids: bytes("materialIds"),
    material_weights: bytes("materialWeights"),
    blocked: Vec::new(),
    speed: Vec::new(),
    props: Vec::new(),
  }
}

/// The made-up world whose heights the grass grows on, and the world whose materials it
/// reads. `GrassCover::new` takes the second and the first's sampler.
pub(super) fn grass_world() -> (MadeUpWorld, World) {
  let made_up = MadeUpWorld::read();
  let carried = Fixture::tracked("grass").extra("world");
  let manifest = Manifest {
    terrains: terrains(&carried),
    ..made_up.manifest.clone()
  };
  let world = materials_of(&carried, manifest);

  (made_up, world)
}

/// The tall world: the grids its heights are read from, and the world whose materials are
/// read. `GrassCover::new` takes the second and the first's sampler.
pub(super) fn tall_world() -> (Grids, World) {
  let carried = Fixture::tracked("grass").extra("tall");
  let grids = Grids::from_entry(&carried);
  let manifest = Manifest {
    width_tiles: carried.field("widthTiles").count(),
    height_tiles: carried.field("heightTiles").count(),
    tile_size_meters: carried.field("tileSizeMeters").number(),
    vertices_per_tile: grids.vertices_per_tile,
    vertex_width: grids.vertex_width,
    vertex_height: grids.vertex_height,
    terrains: terrains(&carried),
    ..blank_manifest()
  };
  let world = materials_of(&carried, manifest);

  (grids, world)
}
