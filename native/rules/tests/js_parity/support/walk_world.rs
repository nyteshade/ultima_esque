//! The made-up world of `tools/fixtures/walk-world.mjs`, rebuilt from the fixture that
//! carries it: the rules world with speed classes, props, landmarks and bridges.

use fixture_support::{Fixture, Grids, JsValue};
use world::{
  Bridge, BridgeAxis, Manifest, PROP_RECORD_BYTES, PropChunk, SpeedClass, World, WorldSampler,
};

use super::blank_manifest::{blank_manifest, terrain};
use super::made_up_world::landmark;

/// The fixture that carries the made-up world.
const WORLD_FIXTURE: &str = "walk-world";

/// One count out of a fixture, as the index it is used as.
fn index(value: &JsValue) -> usize {
  usize::try_from(value.count()).unwrap()
}

/// Reads the world out of `walk-world.json`.
pub(crate) fn walk_world() -> World {
  let fixture = Fixture::tracked(WORLD_FIXTURE);
  let world = fixture.extra("world");
  let grids = Grids::from_fixture(&fixture);
  let manifest = Manifest {
    map: WORLD_FIXTURE.to_owned(),
    width_tiles: world.field("widthTiles").count(),
    height_tiles: world.field("heightTiles").count(),
    tile_size_meters: world.field("tileSizeMeters").number(),
    vertices_per_tile: grids.vertices_per_tile,
    vertex_width: grids.vertex_width,
    vertex_height: grids.vertex_height,
    sea_level: world.field("seaLevel").number(),
    chunk_tiles: world.field("chunkTiles").count(),
    terrains: world
      .field("terrains")
      .list()
      .iter()
      .map(|id| terrain(id.text(), ""))
      .collect(),
    speed_classes: world
      .field("speedClasses")
      .list()
      .iter()
      .map(|class| SpeedClass {
        id: class.field("id").text().to_owned(),
        multiplier: class.field("multiplier").number(),
      })
      .collect(),
    models: world
      .field("models")
      .list()
      .iter()
      .map(|model| model.text().to_owned())
      .collect(),
    landmarks: world
      .field("landmarks")
      .list()
      .iter()
      .map(|place| {
        let mut made = landmark(place.field("kind"), place.field("x"), place.field("y"));

        made.collision_radius_tiles = place.field("collisionRadiusTiles").number();

        made
      })
      .collect(),
    bridges: world
      .field("bridges")
      .list()
      .iter()
      .map(|bridge| Bridge {
        x: bridge.field("x").count(),
        y: bridge.field("y").count(),
        axis: match bridge.field("axis").text() {
          "ew" => BridgeAxis::EastWest,
          "ns" => BridgeAxis::NorthSouth,
          other => panic!("a bridge runs {other:?}"),
        },
        deck_height: bridge.field("deckHeight").number(),
      })
      .collect(),
    prop_chunks: world
      .field("propChunks")
      .list()
      .iter()
      .map(|chunk| PropChunk {
        cx: chunk.field("cx").count(),
        cy: chunk.field("cy").count(),
        offset: index(chunk.field("offset")),
        count: index(chunk.field("count")),
      })
      .collect(),
    prop_record_bytes: PROP_RECORD_BYTES,
    ..blank_manifest()
  };

  World {
    manifest,
    material_weights: vec![0; grids.material_ids.len()],
    heights: grids.heights,
    material_ids: grids.material_ids,
    blocked: grids.blocked,
    speed: grids.speed,
    props: world
      .field("props")
      .list()
      .iter()
      .map(JsValue::byte)
      .collect(),
  }
}

/// The lookups over a made-up world.
pub(crate) fn sampler_of(world: &World) -> WorldSampler<'_> {
  WorldSampler::new(world).unwrap()
}
