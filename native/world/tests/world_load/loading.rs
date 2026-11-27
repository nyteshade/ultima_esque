//! The loading tests.

use super::tiny_world::{TINY_HEIGHTS, TINY_PROPS, TINY_SIDE, TinyWorld};
use std::fs;
use std::path::Path;
use world::{Manifest, PROP_RECORD_BYTES, WORLD_VERSION, World, WorldError};

/// Folder of the built Meridian world, from this crate's folder (`native/world`). Same
/// folder as `output` in `metadata/config/world.meridian.json`.
const MERIDIAN_DIR: &str = "../../build/worlds/meridian";

/// Terrain indices, and weights, stored per vertex.
const MATERIALS_PER_VERTEX: usize = 4;

/// A manifest gone wrong: a name for the made-up world's folder, the change that spoils
/// it, and the message it must be refused with.
type Refusal = (&'static str, fn(&mut Manifest), &'static str);

#[test]
fn the_meridian_world_loads_with_every_checksum_verified() {
  let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(MERIDIAN_DIR);
  let world = World::load(&folder).unwrap();
  let models = world.manifest.models.len();
  let mut records = 0;

  for chunk in &world.manifest.prop_chunks {
    let props = world.chunk_props(chunk.cx, chunk.cy).unwrap();

    assert!(props.iter().all(|prop| usize::from(prop.model) < models));
    records += props.len();
  }

  // The sizes come from the manifest: the world's size is set in its config, and
  // nothing here may assume one.
  let manifest = &world.manifest;
  let vertices = usize::try_from(manifest.vertex_width * manifest.vertex_height).unwrap();
  let chunks = usize::try_from(
    (manifest.width_tiles / manifest.chunk_tiles) * (manifest.height_tiles / manifest.chunk_tiles),
  )
  .unwrap();

  assert_eq!(world.manifest.game, "meridian");
  assert_eq!(
    manifest.vertex_width,
    manifest.width_tiles * manifest.vertices_per_tile
  );
  assert_eq!(world.heights.len(), vertices);
  assert_eq!(world.material_ids.len(), vertices * MATERIALS_PER_VERTEX);
  assert_eq!(
    world.material_weights.len(),
    vertices * MATERIALS_PER_VERTEX
  );
  assert_eq!(world.blocked.len(), vertices);
  assert_eq!(world.speed.len(), vertices);
  assert_eq!(world.manifest.prop_chunks.len(), chunks);
  assert_eq!(records * PROP_RECORD_BYTES, world.props.len());
  assert!(records > 0, "no prop was decoded");
}

#[test]
fn a_small_valid_world_loads_and_its_heights_are_read_little_endian() {
  let tiny = TinyWorld::write("valid");
  let world = World::load(&tiny.folder).unwrap();

  assert_eq!(world.manifest, tiny.manifest);
  assert_eq!(world.heights, TINY_HEIGHTS);
  assert_eq!(
    world.material_ids,
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
  );
  assert_eq!(world.material_weights[0], 16);
  assert_eq!(world.blocked, [0, 30, 60, 90]);
  assert_eq!(world.speed, [3, 2, 1, 0]);
  assert_eq!(world.chunk_props(0, 0).unwrap().len(), TINY_PROPS);
  assert!(matches!(
    world.chunk_props(1, 0),
    Err(WorldError::UnknownChunk { cx: 1, cy: 0 })
  ));
}

#[test]
fn a_binary_with_one_changed_byte_is_refused_by_its_checksum() {
  let tiny = TinyWorld::write("checksum");
  let mut walk = fs::read(tiny.folder.join("walk.u8")).unwrap();

  walk[3] ^= 1;
  fs::write(tiny.folder.join("walk.u8"), walk).unwrap();

  let error = tiny.load_error();

  assert!(matches!(
    error,
    WorldError::WrongChecksum { file: "walk", .. }
  ));
  assert!(error.to_string().contains(&tiny.manifest.files.walk.sha256));
}

#[test]
fn a_binary_of_the_wrong_size_is_refused() {
  let tiny = TinyWorld::write("size");

  fs::write(tiny.folder.join("heights.f32"), [0; 15]).unwrap();

  assert_eq!(
    tiny.load_error().to_string(),
    "heights: read 15 bytes, manifest says 16"
  );
}

#[test]
fn a_missing_binary_is_refused_naming_its_path() {
  let tiny = TinyWorld::write("missing");

  fs::remove_file(tiny.folder.join("props.bin")).unwrap();

  let error = tiny.load_error();

  assert!(matches!(error, WorldError::Read { .. }));
  assert!(error.to_string().contains("props.bin"));
}

#[test]
fn an_unknown_version_is_refused_by_name_and_never_guessed() {
  let mut tiny = TinyWorld::write("version");

  tiny.manifest.version = WORLD_VERSION + 1;
  tiny.write_manifest();

  assert_eq!(
    tiny.load_error().to_string(),
    "unsupported world file: format \"overland-world\" version 2; \
     this build reads format \"overland-world\" version 1"
  );
}

#[test]
fn an_unknown_format_is_refused_by_name() {
  let mut tiny = TinyWorld::write("format");

  tiny.manifest.format = "some-other-world".to_owned();
  tiny.write_manifest();

  let error = tiny.load_error();

  assert!(matches!(error, WorldError::UnsupportedFormat { .. }));
  assert!(error.to_string().contains("\"some-other-world\""));
}

#[test]
fn a_grid_size_the_binaries_do_not_fit_is_refused() {
  let mut tiny = TinyWorld::write("shape");

  tiny.manifest.width_tiles = TINY_SIDE * 2;
  tiny.manifest.vertex_width = TINY_SIDE * 2;
  tiny.write_manifest();

  assert_eq!(
    tiny.load_error().to_string(),
    "heights bytes: found 16, the manifest's sizes need 32"
  );
}

#[test]
fn a_manifest_no_rule_could_work_with_is_refused_naming_the_entry() {
  let refusals: [Refusal; 9] = [
    (
      "tile-zero",
      |manifest| manifest.tile_size_meters = 0.0,
      "world manifest: tileSizeMeters is 0, expected a number above 0",
    ),
    (
      "tile-negative",
      |manifest| manifest.tile_size_meters = -10.0,
      "world manifest: tileSizeMeters is -10, expected a number above 0",
    ),
    (
      "no-height",
      |manifest| {
        manifest.height_tiles = 0;
        manifest.vertex_height = 0;
      },
      "world manifest: heightTiles is 0, expected a whole number of 1 or more",
    ),
    (
      "no-width",
      |manifest| {
        manifest.width_tiles = 0;
        manifest.vertex_width = 0;
      },
      "world manifest: widthTiles is 0, expected a whole number of 1 or more",
    ),
    (
      "no-vertices",
      |manifest| manifest.vertices_per_tile = 0,
      "world manifest: verticesPerTile is 0, expected a whole number of 1 or more",
    ),
    (
      "no-chunk",
      |manifest| manifest.chunk_tiles = 0,
      "world manifest: chunkTiles is 0, expected a whole number of 1 or more",
    ),
    (
      "grid-width",
      |manifest| manifest.vertex_width = TINY_SIDE + 3,
      "world manifest: vertexWidth is 5, expected widthTiles times verticesPerTile, 2",
    ),
    (
      "part-chunk",
      |manifest| {
        manifest.width_tiles = TINY_SIDE + 1;
        manifest.vertex_width = TINY_SIDE + 1;
      },
      "world manifest: widthTiles is 3, expected a whole number of chunks of 2 tiles",
    ),
    (
      "record-size",
      |manifest| manifest.prop_record_bytes = PROP_RECORD_BYTES + 1,
      "world manifest: propRecordBytes is 11, expected 10",
    ),
  ];

  for (name, change, message) in refusals {
    let mut tiny = TinyWorld::write(name);

    change(&mut tiny.manifest);
    tiny.write_manifest();

    let error = tiny.load_error();

    assert!(
      matches!(error, WorldError::BadManifestValue { .. }),
      "{name}: {error:?}"
    );
    assert_eq!(error.to_string(), message, "{name}");
  }
}

#[test]
fn a_grid_that_names_a_terrain_or_a_pace_the_manifest_does_not_list_is_refused() {
  let mut few_terrains = TinyWorld::write("few-terrains");
  let mut few_paces = TinyWorld::write("few-paces");

  few_terrains.manifest.terrains.truncate(10);
  few_terrains.write_manifest();
  few_paces.manifest.speed_classes.truncate(2);
  few_paces.write_manifest();

  assert_eq!(
    few_terrains.load_error().to_string(),
    "the grid names terrain 15, and the manifest lists only 10"
  );
  assert_eq!(
    few_paces.load_error().to_string(),
    "the grid names speed class 3, and the manifest lists only 2"
  );
}

#[test]
fn a_manifest_checks_its_own_sizes_without_being_loaded() {
  let tiny = TinyWorld::write("check");
  let mut manifest = tiny.manifest.clone();

  assert!(manifest.check().is_ok());

  manifest.sea_level = f64::INFINITY;

  assert_eq!(
    manifest.check().unwrap_err().to_string(),
    // The number is written as manifest-check.mjs writes it: `Infinity`, not Rust's `inf`.
    "world manifest: seaLevel is Infinity, expected a finite number"
  );
}

#[test]
fn a_manifest_with_an_entry_the_schema_does_not_have_is_refused() {
  let tiny = TinyWorld::write("unknown-entry");
  let mut document = serde_json::to_value(&tiny.manifest).unwrap();

  document["surprise"] = serde_json::Value::Bool(true);
  fs::write(tiny.folder.join("manifest.json"), document.to_string()).unwrap();

  let error = tiny.load_error();

  assert!(matches!(error, WorldError::Manifest { .. }));
  assert!(error.to_string().contains("surprise"));
}
