//! The sizes a manifest must have before any rule is handed it. Mirrors `checkManifest`
//! in `shared/manifest-check.mjs`.

use super::manifest::Manifest;
use crate::js_number::number_text;
use crate::prop_record::PROP_RECORD_BYTES;
use crate::world_error::WorldError;

/// What a count of tiles, of vertices to a tile or of tiles to a chunk must be. Same
/// words as in manifest-check.mjs.
const WHOLE_FROM_ONE: &str = "a whole number of 1 or more";

/// Refuses one entry: what it holds and what was expected.
fn refuse<T>(
  entry: &'static str,
  found: impl ToString,
  expected: impl Into<String>,
) -> Result<T, WorldError> {
  Err(WorldError::BadManifestValue {
    entry,
    found: found.to_string(),
    expected: expected.into(),
  })
}

impl Manifest {
  /// Checks the sizes every rule divides by, multiplies by or counts with, so that no
  /// rule is handed a tile of no size or a map of no height. [`crate::World::load`] calls
  /// this before it reads a binary.
  ///
  /// `metadata/schema/world-manifest.schema.json` states the same bounds for one entry at
  /// a time; this also holds the entries to each other, which a schema cannot.
  ///
  /// # Errors
  ///
  /// [`WorldError::BadManifestValue`] naming the first entry at fault: a count of tiles,
  /// of vertices per tile or of tiles per chunk that is zero, a tile size that is not a
  /// number above zero, a sea level that is not finite, a grid size that is not the
  /// tiles times the vertices per tile, a map that is not a whole number of chunks, a
  /// prop record of a size this build does not read, or a landmark whose rotation is not
  /// its facing's, that covers no ground, or that has a gate and does not face square to
  /// the map.
  pub fn check(&self) -> Result<(), WorldError> {
    let counts = [
      ("widthTiles", self.width_tiles),
      ("heightTiles", self.height_tiles),
      ("verticesPerTile", self.vertices_per_tile),
      ("chunkTiles", self.chunk_tiles),
    ];

    for (entry, count) in counts {
      if count == 0 {
        return refuse(entry, count, WHOLE_FROM_ONE);
      }
    }

    if !self.tile_size_meters.is_finite() || self.tile_size_meters <= 0.0 {
      // A number is written as manifest-check.mjs writes it: `String(found)`.
      return refuse(
        "tileSizeMeters",
        number_text(self.tile_size_meters),
        "a number above 0",
      );
    }

    if !self.sea_level.is_finite() {
      return refuse("seaLevel", number_text(self.sea_level), "a finite number");
    }

    let grids = [
      (
        "vertexWidth",
        self.vertex_width,
        "widthTiles",
        self.width_tiles,
      ),
      (
        "vertexHeight",
        self.vertex_height,
        "heightTiles",
        self.height_tiles,
      ),
    ];

    for (entry, vertices, tiles_entry, tiles) in grids {
      let needed = u64::from(tiles) * u64::from(self.vertices_per_tile);

      if u64::from(vertices) != needed {
        return refuse(
          entry,
          vertices,
          format!("{tiles_entry} times verticesPerTile, {needed}"),
        );
      }

      // `chunk_tiles` was found to be above zero, so the remainder cannot fail.
      if tiles.checked_rem(self.chunk_tiles) != Some(0) {
        return refuse(
          tiles_entry,
          tiles,
          format!("a whole number of chunks of {} tiles", self.chunk_tiles),
        );
      }
    }

    if self.prop_record_bytes != PROP_RECORD_BYTES {
      return refuse(
        "propRecordBytes",
        self.prop_record_bytes,
        PROP_RECORD_BYTES.to_string(),
      );
    }

    for landmark in &self.landmarks {
      // The facing itself is one of the eight by its type. Its turn is compared bit for
      // bit: both are the same product of a whole number and a quarter of pi.
      #[expect(
        clippy::float_cmp,
        reason = "the rotation is written as exactly this product, so any other value is wrong"
      )]
      if landmark.rotation != landmark.facing.turn() {
        return refuse(
          "landmarks.rotation",
          number_text(landmark.rotation),
          format!(
            "the turn of its facing, {}",
            number_text(landmark.facing.turn())
          ),
        );
      }

      for (entry, size) in [
        ("landmarks.widthTiles", landmark.width_tiles),
        ("landmarks.depthTiles", landmark.depth_tiles),
      ] {
        if !size.is_finite() || size <= 0.0 {
          return refuse(entry, number_text(size), "a number above 0");
        }
      }

      if landmark.gate.is_some() && !landmark.facing.is_cardinal() {
        return refuse(
          "landmarks.facing",
          landmark.facing.name(),
          "south, east, north or west for a place with a gate",
        );
      }
    }

    Ok(())
  }
}
