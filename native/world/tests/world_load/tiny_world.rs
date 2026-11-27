//! A small made-up world on disk.

use std::fs;
use std::path::PathBuf;
use world::checksum::sha256_hex;
use world::{
  BuildInputs, FileEntry, Manifest, PROP_RECORD_BYTES, PropChunk, SpeedClass, Terrain,
  WORLD_FORMAT, WORLD_VERSION, World, WorldError, WorldFiles, WrapAxes,
};

/// Side of the made-up world's grid, in vertices: the smallest that has a seam.
pub(crate) const TINY_SIDE: u32 = 2;

/// Heights of the made-up world, row-major, in tiles. Values a float32 holds exactly.
pub(crate) const TINY_HEIGHTS: [f32; 4] = [0.5, -1.25, 3.0, 1024.0];

/// Bytes the materials binary holds per vertex: four terrain indices and four weights.
const MATERIAL_BYTES_PER_VERTEX: usize = 8;

/// Each blocked value is this much more than the one before.
const WALK_STEP: usize = 30;

/// The byte every made-up prop record is filled with. Any value would do.
const PROP_FILL: u8 = 7;

/// Side of one tile of the made-up world, in meters. The same as Meridian's.
const TILE_METERS: f64 = 10.0;

/// Props in the made-up world.
pub(crate) const TINY_PROPS: usize = 2;

/// A made-up world on disk, in a folder of its own that is removed when this is dropped.
pub(crate) struct TinyWorld {
  /// The folder holding the manifest and the four binaries.
  pub(crate) folder: PathBuf,
  /// The manifest as written, for a test to change and write again.
  pub(crate) manifest: Manifest,
}

impl TinyWorld {
  /// Writes a small valid world into a fresh folder named for the test.
  pub(crate) fn write(test: &str) -> Self {
    let folder = std::env::temp_dir().join(format!("overland-{}-{test}", std::process::id()));
    let vertices = usize::try_from(TINY_SIDE * TINY_SIDE).unwrap();
    let heights: Vec<u8> = TINY_HEIGHTS
      .iter()
      .flat_map(|height| height.to_le_bytes())
      .collect();
    let materials: Vec<u8> = (0..vertices * MATERIAL_BYTES_PER_VERTEX)
      .map(|index| u8::try_from(index).unwrap())
      .collect();
    // The blocked half climbs in steps; the speed half counts down through the speed
    // classes, so neither half can be mistaken for the other.
    let walk: Vec<u8> = (0..vertices)
      .map(|index| index * WALK_STEP)
      .chain((0..vertices).rev())
      .map(|value| u8::try_from(value).unwrap())
      .collect();
    let props = vec![PROP_FILL; TINY_PROPS * PROP_RECORD_BYTES];
    let entry = |path: &str, bytes: &[u8]| {
      fs::write(folder.join(path), bytes).unwrap();

      FileEntry {
        path: path.to_owned(),
        bytes: u64::try_from(bytes.len()).unwrap(),
        sha256: sha256_hex(bytes),
        format: String::new(),
      }
    };

    fs::create_dir_all(&folder).unwrap();

    let manifest = Manifest {
      format: WORLD_FORMAT.to_owned(),
      version: WORLD_VERSION,
      game: "tiny".to_owned(),
      map: "world".to_owned(),
      width_tiles: TINY_SIDE,
      height_tiles: TINY_SIDE,
      tile_size_meters: TILE_METERS,
      vertices_per_tile: 1,
      vertex_width: TINY_SIDE,
      vertex_height: TINY_SIDE,
      sea_level: 0.0,
      wrap: WrapAxes { x: true, y: true },
      chunk_tiles: TINY_SIDE,
      // One terrain for every index the materials binary names, and one speed class for
      // every vertex: the grids may name nothing the manifest does not list.
      terrains: (0..vertices * MATERIAL_BYTES_PER_VERTEX / 2)
        .map(|index| Terrain {
          id: format!("terrain{index}"),
          material: "grass".to_owned(),
          color: "#6f9a47".to_owned(),
          water: None,
        })
        .collect(),
      speed_classes: (0..vertices)
        .map(|index| SpeedClass {
          id: format!("pace{index}"),
          multiplier: 1.0,
        })
        .collect(),
      models: Vec::new(),
      landmarks: Vec::new(),
      bridges: Vec::new(),
      files: WorldFiles {
        heights: entry("heights.f32", &heights),
        materials: entry("materials.u8", &materials),
        walk: entry("walk.u8", &walk),
        props: entry("props.bin", &props),
      },
      prop_chunks: vec![PropChunk {
        cx: 0,
        cy: 0,
        offset: 0,
        count: TINY_PROPS,
      }],
      prop_record_bytes: PROP_RECORD_BYTES,
      inputs: BuildInputs {
        map_sha256: String::new(),
        tile_table_sha256: String::new(),
        catalog_sha256: String::new(),
        config_sha256: String::new(),
        footprints_sha256: String::new(),
        source: serde_json::Value::Null,
      },
    };
    let world = Self { folder, manifest };

    world.write_manifest();

    world
  }

  /// Writes the manifest again, after a test has changed it.
  pub(crate) fn write_manifest(&self) {
    let text = serde_json::to_string_pretty(&self.manifest).unwrap();

    fs::write(self.folder.join("manifest.json"), text).unwrap();
  }

  /// Loads the world and returns the error it must fail with.
  pub(crate) fn load_error(&self) -> WorldError {
    World::load(&self.folder).unwrap_err()
  }
}

impl Drop for TinyWorld {
  fn drop(&mut self) {
    // Best effort: a folder left in the temp directory harms nothing.
    let _ = fs::remove_dir_all(&self.folder);
  }
}
