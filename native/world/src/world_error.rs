//! Everything that can go wrong reading a world.

use crate::manifest::{WORLD_FORMAT, WORLD_VERSION};
use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::io::Error as IoError;
use std::path::PathBuf;

/// Why a world could not be read or used. Each message names what was found and what
/// was expected.
#[derive(Debug)]
pub enum WorldError {
  /// A file of the world could not be read from disk.
  Read {
    /// The file that was asked for.
    path: PathBuf,
    /// What the operating system said.
    source: IoError,
  },
  /// The manifest is not JSON, or does not have the shape of a world manifest.
  Manifest {
    /// The manifest file.
    path: PathBuf,
    /// What the parser said.
    source: serde_json::Error,
  },
  /// The manifest names a format or version this build does not read.
  UnsupportedFormat {
    /// The manifest's `format`, as JSON text.
    format: String,
    /// The manifest's `version`, as JSON text.
    version: String,
  },
  /// An entry of the manifest holds a value no rule could work with, such as a tile of
  /// no size.
  BadManifestValue {
    /// The entry, as the manifest spells it, such as `tileSizeMeters`.
    entry: &'static str,
    /// What it holds.
    found: String,
    /// What it should hold, in words.
    expected: String,
  },
  /// One of the index grids names something the manifest does not list.
  NotListed {
    /// What the grid's numbers name: `terrain` or `speed class`.
    what: &'static str,
    /// The largest number found in the grid.
    index: u8,
    /// How many the manifest lists.
    listed: usize,
  },
  /// A binary is not the size the manifest says.
  WrongSize {
    /// Which binary: `heights`, `materials`, `walk` or `props`.
    file: &'static str,
    /// Bytes read from disk.
    read: u64,
    /// Bytes the manifest says.
    expected: u64,
  },
  /// A binary does not hash to the checksum the manifest carries.
  WrongChecksum {
    /// Which binary: `heights`, `materials`, `walk` or `props`.
    file: &'static str,
    /// SHA-256 of what was read.
    computed: String,
    /// SHA-256 the manifest says.
    expected: String,
  },
  /// A count in the manifest disagrees with the size the grid or the records need.
  WrongShape {
    /// What was measured, in words, such as `heights bytes`.
    what: &'static str,
    /// The figure found.
    found: u64,
    /// The figure the manifest's own sizes call for.
    expected: u64,
  },
  /// A prop record was asked for past the end of the prop data.
  PropRecordOutOfRange {
    /// Byte offset the record would start at.
    offset: usize,
    /// Bytes of prop data there are.
    available: usize,
  },
  /// A chunk was asked for that the manifest does not list.
  UnknownChunk {
    /// Chunk column asked for.
    cx: u32,
    /// Chunk row asked for.
    cy: u32,
  },
  /// A terrain's colour is not written as `#rrggbb`.
  BadColor {
    /// The terrain's `id`.
    terrain: String,
    /// The colour text found.
    color: String,
  },
}

impl Display for WorldError {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    match self {
      Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
      Self::Manifest { path, source } => {
        write!(f, "{} is not a world manifest: {source}", path.display())
      }
      Self::UnsupportedFormat { format, version } => write!(
        f,
        "unsupported world file: format {format} version {version}; \
         this build reads format \"{WORLD_FORMAT}\" version {WORLD_VERSION}"
      ),
      Self::BadManifestValue {
        entry,
        found,
        expected,
      } => write!(f, "world manifest: {entry} is {found}, expected {expected}"),
      Self::NotListed {
        what,
        index,
        listed,
      } => write!(
        f,
        "the grid names {what} {index}, and the manifest lists only {listed}"
      ),
      Self::WrongSize {
        file,
        read,
        expected,
      } => write!(f, "{file}: read {read} bytes, manifest says {expected}"),
      Self::WrongChecksum {
        file,
        computed,
        expected,
      } => write!(f, "{file}: SHA-256 is {computed}, manifest says {expected}"),
      Self::WrongShape {
        what,
        found,
        expected,
      } => write!(
        f,
        "{what}: found {found}, the manifest's sizes need {expected}"
      ),
      Self::PropRecordOutOfRange { offset, available } => write!(
        f,
        "prop record at byte {offset} runs past the end of {available} bytes of prop data"
      ),
      Self::UnknownChunk { cx, cy } => {
        write!(f, "chunk {cx},{cy} is not in the manifest's propChunks")
      }
      Self::BadColor { terrain, color } => write!(
        f,
        "terrain \"{terrain}\" has colour \"{color}\", expected # and six hex digits"
      ),
    }
  }
}

impl Error for WorldError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      Self::Read { source, .. } => Some(source),
      Self::Manifest { source, .. } => Some(source),
      _ => None,
    }
  }
}
