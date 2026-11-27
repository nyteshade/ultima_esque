//! A loaded world. Mirrors `loadWorld` in `shared/world-loader.mjs`: both check the
//! manifest's sizes, each binary's size and SHA-256, that the binaries fit the grid, and
//! that the grids name only terrains and speed classes the manifest lists.

use crate::checksum::sha256_hex;
use crate::manifest::{FileEntry, Manifest, WORLD_FORMAT, WORLD_VERSION};
use crate::prop_record::{PROP_RECORD_BYTES, PropRecord};
use crate::world_error::WorldError;
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Name of the manifest inside a world folder. Same value as in world-loader.mjs.
const MANIFEST_FILE: &str = "manifest.json";

/// Bytes in one stored height: a float32.
const HEIGHT_BYTES: usize = 4;

/// Terrains stored per vertex: the four strongest, strongest first. Same value as the
/// `* 4` in world-loader.mjs and world-sampler.mjs.
pub const MATERIALS_PER_VERTEX: u32 = 4;

/// The materials binary holds this many equal parts: the indices, then the weights.
/// The walk binary likewise: the blocked values, then the speed classes.
const HALVES: usize = 2;

/// One precomputed world, read whole into memory.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
  /// The parsed manifest.
  pub manifest: Manifest,
  /// Ground height per vertex, row-major, in tiles above sea level.
  pub heights: Vec<f32>,
  /// Four terrain indices per vertex, strongest first.
  pub material_ids: Vec<u8>,
  /// Four weights per vertex, matching `material_ids` and summing to 255.
  pub material_weights: Vec<u8>,
  /// Blocked value per vertex. 128 or more is blocked.
  pub blocked: Vec<u8>,
  /// Speed class index per vertex.
  pub speed: Vec<u8>,
  /// Prop records for every chunk, back to back.
  pub props: Vec<u8>,
}

impl World {
  /// Reads a world folder: the manifest and the four binaries it names.
  ///
  /// # Errors
  ///
  /// A [`WorldError`] when a file cannot be read, the manifest is not a version-1
  /// `overland-world` manifest or holds a size no rule could work with (see
  /// [`Manifest::check`]), a binary's size or SHA-256 differs from the manifest, the
  /// sizes do not fit the grid the manifest describes, or a grid names a terrain or a
  /// speed class the manifest does not list.
  pub fn load(folder: &Path) -> Result<Self, WorldError> {
    let manifest = read_manifest(folder)?;
    let files = &manifest.files;
    let heights = read_binary(folder, "heights", &files.heights)?;
    let mut material_ids = read_binary(folder, "materials", &files.materials)?;
    let mut blocked = read_binary(folder, "walk", &files.walk)?;
    let props = read_binary(folder, "props", &files.props)?;
    let vertices = u64::from(manifest.vertex_width) * u64::from(manifest.vertex_height);
    let per_vertex = u64::from(MATERIALS_PER_VERTEX);

    shape(
      "heights bytes",
      heights.len(),
      vertices * HEIGHT_BYTES as u64,
    )?;
    shape(
      "materials bytes",
      material_ids.len(),
      vertices * per_vertex * HALVES as u64,
    )?;
    shape("walk bytes", blocked.len(), vertices * HALVES as u64)?;

    for chunk in &manifest.prop_chunks {
      let end = chunk.count as u64 * PROP_RECORD_BYTES as u64 + chunk.offset as u64;

      if end > props.len() as u64 {
        return Err(WorldError::WrongShape {
          what: "end of a prop chunk, in bytes",
          found: end,
          expected: props.len() as u64,
        });
      }
    }

    // Each of these two binaries is two equal parts, back to back; the sizes were just
    // checked, so half the length is where the second part starts.
    let material_weights = material_ids.split_off(material_ids.len() / HALVES);
    let speed = blocked.split_off(blocked.len() / HALVES);
    // `as_chunks` also returns the bytes left over; the size check above leaves none.
    let (height_bytes, _) = heights.as_chunks::<HEIGHT_BYTES>();
    let heights = height_bytes
      .iter()
      .map(|bytes| f32::from_le_bytes(*bytes))
      .collect();

    // Every number in the two index grids must name something the manifest lists, or a
    // rule that reads the terrain or the pace of a place would find nothing there.
    listed("terrain", &material_ids, manifest.terrains.len())?;
    listed("speed class", &speed, manifest.speed_classes.len())?;

    Ok(Self {
      manifest,
      heights,
      material_ids,
      material_weights,
      blocked,
      speed,
      props,
    })
  }

  /// Decodes every prop of one chunk, in file order.
  ///
  /// # Errors
  ///
  /// [`WorldError::UnknownChunk`] when the manifest lists no such chunk, and
  /// [`WorldError::PropRecordOutOfRange`] when its records run past the prop data.
  pub fn chunk_props(&self, cx: u32, cy: u32) -> Result<Vec<PropRecord>, WorldError> {
    let chunks = &self.manifest.prop_chunks;
    // The precompute step lists the chunks row by row, so a chunk is first looked for
    // where that puts it: a lookup that does not grow with the map. A list in any other
    // order is still searched.
    let across = self.manifest.width_tiles / self.manifest.chunk_tiles.max(1);
    let at = usize::try_from(u64::from(cy) * u64::from(across) + u64::from(cx)).ok();
    let chunk = at
      .and_then(|index| chunks.get(index))
      .filter(|chunk| chunk.cx == cx && chunk.cy == cy)
      .or_else(|| chunks.iter().find(|chunk| chunk.cx == cx && chunk.cy == cy))
      .ok_or(WorldError::UnknownChunk { cx, cy })?;

    (0..chunk.count)
      .map(|index| PropRecord::decode(&self.props, chunk.offset + index * PROP_RECORD_BYTES))
      .collect()
  }
}

/// Reads and checks `manifest.json`. The format and version are checked before the rest
/// of the shape, so a newer world is refused by name instead of as a parse error; the
/// sizes are checked last, once the shape is known.
fn read_manifest(folder: &Path) -> Result<Manifest, WorldError> {
  let path = folder.join(MANIFEST_FILE);
  let bytes = fs::read(&path).map_err(|source| WorldError::Read {
    path: path.clone(),
    source,
  })?;
  let document: Value = serde_json::from_slice(&bytes).map_err(|source| WorldError::Manifest {
    path: path.clone(),
    source,
  })?;
  let (format, version) = (&document["format"], &document["version"]);

  if format != WORLD_FORMAT || version != WORLD_VERSION {
    return Err(WorldError::UnsupportedFormat {
      format: format.to_string(),
      version: version.to_string(),
    });
  }

  let manifest: Manifest =
    serde_json::from_value(document).map_err(|source| WorldError::Manifest { path, source })?;

  manifest.check()?;

  Ok(manifest)
}

/// Reads one binary and holds it to the size and SHA-256 its manifest entry gives.
fn read_binary(
  folder: &Path,
  file: &'static str,
  entry: &FileEntry,
) -> Result<Vec<u8>, WorldError> {
  let path = folder.join(&entry.path);
  let bytes = fs::read(&path).map_err(|source| WorldError::Read { path, source })?;

  if bytes.len() as u64 != entry.bytes {
    return Err(WorldError::WrongSize {
      file,
      read: bytes.len() as u64,
      expected: entry.bytes,
    });
  }

  let computed = sha256_hex(&bytes);

  if computed != entry.sha256 {
    return Err(WorldError::WrongChecksum {
      file,
      computed,
      expected: entry.sha256.clone(),
    });
  }

  Ok(bytes)
}

/// Fails if a grid of indices names something past the end of the manifest's list.
fn listed(what: &'static str, grid: &[u8], listed: usize) -> Result<(), WorldError> {
  match grid.iter().copied().max() {
    Some(index) if usize::from(index) >= listed => Err(WorldError::NotListed {
      what,
      index,
      listed,
    }),
    _ => Ok(()),
  }
}

/// Fails unless a measured count is the one the manifest's sizes call for.
fn shape(what: &'static str, found: usize, expected: u64) -> Result<(), WorldError> {
  if found as u64 == expected {
    return Ok(());
  }

  Err(WorldError::WrongShape {
    what,
    found: found as u64,
    expected,
  })
}
