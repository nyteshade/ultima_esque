//! The made-up world of `tools/fixtures/rules-world.mjs`, rebuilt from the fixture that
//! carries its grids.

use fixture_support::{Fixture, Grids, JsValue};
use world::{Facing, Landmark, Manifest, WorldSampler};

use super::blank_manifest::{blank_manifest, terrain};

/// The fixture that carries the made-up world.
const WORLD_FIXTURE: &str = "rules-world";

/// The made-up world: its grids and a manifest that describes them.
pub(crate) struct MadeUpWorld {
  /// The grids, read out of the fixture.
  grids: Grids,
  /// A manifest with the fixture's sizes, sea level and terrains, and nothing else:
  /// no landmarks, no files.
  pub(crate) manifest: Manifest,
}

impl MadeUpWorld {
  /// Reads the world out of `rules-world.json`.
  pub(crate) fn read() -> Self {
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
      chunk_tiles: world.field("widthTiles").count(),
      terrains: world
        .field("terrains")
        .list()
        .iter()
        .map(|id| terrain(id.text(), ""))
        .collect(),
      ..blank_manifest()
    };

    Self { grids, manifest }
  }

  /// The lookups over the world's grids.
  pub(crate) fn sampler(&self) -> WorldSampler<'_> {
    self.grids.sampler()
  }

  /// The world's manifest with another tile size, in meters, and sea level, in tiles,
  /// as the fixtures' cases give them.
  pub(crate) fn manifest_with(&self, tile_size_meters: &JsValue, sea_level: &JsValue) -> Manifest {
    Manifest {
      tile_size_meters: tile_size_meters.number(),
      sea_level: sea_level.number(),
      ..self.manifest.clone()
    }
  }

  /// The world's manifest with another sea level, in tiles.
  pub(crate) fn manifest_at_sea_level(&self, sea_level: &JsValue) -> Manifest {
    Manifest {
      sea_level: sea_level.number(),
      ..self.manifest.clone()
    }
  }
}

/// A landmark of this kind at this place, in tiles, from three values of a fixture case.
/// The rest of a landmark is nothing the rules read.
pub(crate) fn landmark(kind: &JsValue, x: &JsValue, y: &JsValue) -> Landmark {
  Landmark {
    kind: kind.text().to_owned(),
    model: String::new(),
    name: String::new(),
    x: x.number(),
    y: y.number(),
    rotation: 0.0,
    facing: Facing::South,
    height: 0.0,
    width_tiles: 0.0,
    depth_tiles: 0.0,
    footprint_tiles: 0.0,
    rise_tiles: 0.0,
    gate: None,
    collision_radius_tiles: 0.0,
    visible_from_tiles: 0.0,
    tiles: 1,
  }
}

/// A landmark of `kind` at true scale, from five values of a fixture case: the ground it
/// covers across its front and from front to back, in tiles, which way it faces, and its
/// place.
pub(crate) fn landmark_covering(kind: &str, args: &[JsValue]) -> Landmark {
  Landmark {
    kind: kind.to_owned(),
    model: String::new(),
    name: String::new(),
    x: args[3].number(),
    y: args[4].number(),
    rotation: 0.0,
    facing: serde_json::from_value(serde_json::Value::String(args[2].text().to_owned()))
      .expect("the case names a facing"),
    height: 0.0,
    width_tiles: args[0].number(),
    depth_tiles: args[1].number(),
    footprint_tiles: 0.0,
    rise_tiles: 0.0,
    gate: None,
    collision_radius_tiles: 0.0,
    visible_from_tiles: 0.0,
    tiles: 1,
  }
}
