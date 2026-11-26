//! Every way drawing can fail.

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::path::PathBuf;

use rules::RulesError;
use world::WorldError;

/// Why drawing stopped. Each message names what was found and what was expected.
#[derive(Debug)]
pub enum RenderError {
  /// No GPU adapter matched the request.
  NoAdapter(wgpu::RequestAdapterError),
  /// The adapter refused to open a device with the requested features and limits.
  NoDevice(wgpu::RequestDeviceError),
  /// A surface could not be created for the window.
  CreateSurface(wgpu::CreateSurfaceError),
  /// The adapter cannot present to the window's surface: it offered no formats.
  SurfaceUnsupported {
    /// Name of the adapter that was asked.
    adapter: String,
  },
  /// The GPU did not finish submitted work within the wait limit.
  GpuWait(wgpu::PollError),
  /// The GPU refused to map a buffer for reading.
  BufferMap(wgpu::BufferAsyncError),
  /// The GPU went idle without reporting whether a buffer was mapped.
  BufferMapNotReported,
  /// A mapped buffer's bytes could not be borrowed.
  MappedRange(wgpu::MapRangeError),
  /// The resolved timestamp buffer was not the expected size.
  TimestampBytes {
    /// Bytes read back.
    found: usize,
    /// Bytes two 64-bit timestamps occupy.
    expected: usize,
  },
  /// The texels handed over for a texture are not as many bytes as its size needs.
  TextureBytes {
    /// Bytes handed over.
    found: usize,
    /// Bytes a texture of that size and kind holds.
    expected: usize,
  },
  /// A texture to read back is not 8-bit RGBA.
  ReadbackFormat(wgpu::TextureFormat),
  /// A picture's size is zero, or more than the GPU can hold in one texture.
  TargetSize {
    /// Width asked for, in pixels.
    width: u32,
    /// Height asked for, in pixels.
    height: u32,
    /// The longest side this GPU allows, in pixels.
    limit: u32,
  },
  /// wgpu reported an error (validation, out of memory or internal) outside an error scope.
  Gpu(String),
  /// A file could not be created.
  CreateFile {
    /// The file that was being created.
    path: PathBuf,
    /// What the operating system said.
    source: std::io::Error,
  },
  /// Pixels could not be encoded or written as a PNG.
  WritePng {
    /// The file that was being written.
    path: PathBuf,
    /// What the encoder said.
    source: png::EncodingError,
  },
  /// The world's own data is at fault, such as a terrain colour that is not `#rrggbb`.
  World(WorldError),
  /// A rule could not answer about the world, such as the ground colour of a vertex the
  /// world does not hold.
  Rules(RulesError),
  /// A thread that builds chunk meshes stopped without answering.
  ChunkBuilderStopped {
    /// How many chunks were still being built.
    pending: usize,
  },
  /// A thread that builds cells of ground cover stopped without answering.
  CellBuilderStopped {
    /// How many cells were still being built.
    pending: usize,
  },
  /// Whoever says what stands in a chunk could not answer for one.
  Things(String),
  /// The world is of a shape this renderer does not draw.
  UnsupportedWorld {
    /// What was looked at, in words, such as `chunkTiles`.
    what: &'static str,
    /// The value found.
    found: String,
    /// What this renderer draws.
    expected: &'static str,
  },
  /// A vertex of the world's grid names something the world does not hold.
  OutsideWorld {
    /// What was being read, in words, such as `height`.
    what: &'static str,
    /// The position asked for.
    index: f64,
    /// How many entries there are.
    available: usize,
  },
}

impl Display for RenderError {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    match self {
      Self::Things(why) => write!(f, "what stands in a chunk could not be worked out: {why}"),
      Self::NoAdapter(source) => write!(f, "no GPU adapter is available: {source}"),
      Self::NoDevice(source) => write!(f, "the adapter did not open a device: {source}"),
      Self::CreateSurface(source) => write!(f, "no surface for the window: {source}"),
      Self::SurfaceUnsupported { adapter } => write!(
        f,
        "adapter \"{adapter}\" offers no formats for the window's surface, expected at least one"
      ),
      Self::GpuWait(source) => write!(f, "waiting for the GPU failed: {source}"),
      Self::BufferMap(source) => write!(f, "a buffer could not be mapped for reading: {source}"),
      Self::BufferMapNotReported => write!(
        f,
        "the GPU went idle without reporting the buffer map, expected its result by then"
      ),
      Self::MappedRange(source) => write!(f, "a mapped buffer could not be read: {source}"),
      Self::TimestampBytes { found, expected } => {
        write!(
          f,
          "timestamp results are {found} bytes, expected {expected}"
        )
      }
      Self::TextureBytes { found, expected } => {
        write!(
          f,
          "a texture's texels are {found} bytes, expected {expected}"
        )
      }
      Self::ReadbackFormat(format) => write!(
        f,
        "cannot read back a {format:?} texture, expected Rgba8Unorm or Rgba8UnormSrgb"
      ),
      Self::TargetSize {
        width,
        height,
        limit,
      } => write!(
        f,
        "cannot draw a {width}x{height} picture, expected each side from 1 to {limit} pixels"
      ),
      Self::Gpu(message) => write!(f, "wgpu reported an error: {message}"),
      Self::CreateFile { path, source } => write!(f, "cannot create {}: {source}", path.display()),
      Self::WritePng { path, source } => write!(f, "cannot write PNG {}: {source}", path.display()),
      Self::World(source) => write!(f, "{source}"),
      Self::Rules(source) => write!(f, "{source}"),
      Self::ChunkBuilderStopped { pending } => write!(
        f,
        "the chunk builder stopped with {pending} chunks unbuilt, expected each to be answered"
      ),
      Self::CellBuilderStopped { pending } => write!(
        f,
        "the builder of ground cover stopped with {pending} cells unbuilt, expected each to be \
         answered"
      ),
      Self::UnsupportedWorld {
        what,
        found,
        expected,
      } => write!(
        f,
        "cannot draw this world: {what} is {found}, expected {expected}"
      ),
      Self::OutsideWorld {
        what,
        index,
        available,
      } => write!(
        f,
        "the world has no {what} at position {index}, expected a position below {available}"
      ),
    }
  }
}

impl Error for RenderError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      Self::NoAdapter(source) => Some(source),
      Self::NoDevice(source) => Some(source),
      Self::CreateSurface(source) => Some(source),
      Self::GpuWait(source) => Some(source),
      Self::BufferMap(source) => Some(source),
      Self::CreateFile { source, .. } => Some(source),
      Self::WritePng { source, .. } => Some(source),
      Self::World(source) => Some(source),
      Self::Rules(source) => Some(source),
      _ => None,
    }
  }
}

impl From<RulesError> for RenderError {
  fn from(source: RulesError) -> Self {
    Self::Rules(source)
  }
}

impl From<WorldError> for RenderError {
  fn from(source: WorldError) -> Self {
    Self::World(source)
  }
}
