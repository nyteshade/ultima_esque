//! Every way the probe can fail.

use std::fmt;
use std::path::PathBuf;

/// Why the probe stopped. Each message names what was found and what was expected.
#[derive(Debug)]
pub enum ProbeError {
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
  /// A texture to read back is not 8-bit RGBA.
  ReadbackFormat(wgpu::TextureFormat),
  /// A texture's byte size does not fit the integer types the copy uses.
  TextureTooLarge {
    /// Width in pixels.
    width: u32,
    /// Height in pixels.
    height: u32,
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
  /// The event loop could not be created or stopped with an error.
  EventLoop(winit::error::EventLoopError),
  /// The operating system refused to create a window.
  CreateWindow(winit::error::OsError),
  /// The cursor could not be locked or confined on this platform.
  CursorGrab(winit::error::ExternalError),
  /// A command-line argument was not understood. The text says which and what was expected.
  Argument(String),
}

impl fmt::Display for ProbeError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoAdapter(source) => write!(f, "no GPU adapter is available: {source}"),
      Self::NoDevice(source) => write!(f, "the adapter did not open a device: {source}"),
      Self::CreateSurface(source) => write!(f, "no surface for the window: {source}"),
      Self::SurfaceUnsupported { adapter } => {
        write!(
          f,
          "adapter \"{adapter}\" offers no formats for the window's surface, expected at least one"
        )
      }
      Self::GpuWait(source) => write!(f, "waiting for the GPU failed: {source}"),
      Self::BufferMap(source) => write!(f, "a buffer could not be mapped for reading: {source}"),
      Self::BufferMapNotReported => {
        write!(
          f,
          "the GPU went idle without reporting the buffer map, expected its result by then"
        )
      }
      Self::MappedRange(source) => write!(f, "a mapped buffer could not be read: {source}"),
      Self::TimestampBytes { found, expected } => {
        write!(
          f,
          "timestamp results are {found} bytes, expected {expected}"
        )
      }
      Self::ReadbackFormat(format) => {
        write!(
          f,
          "cannot read back a {format:?} texture, expected Rgba8Unorm or Rgba8UnormSrgb"
        )
      }
      Self::TextureTooLarge { width, height } => {
        write!(
          f,
          "a {width}x{height} texture is too large to read back in one copy"
        )
      }
      Self::Gpu(message) => write!(f, "wgpu reported an error: {message}"),
      Self::CreateFile { path, source } => write!(f, "cannot create {}: {source}", path.display()),
      Self::WritePng { path, source } => write!(f, "cannot write PNG {}: {source}", path.display()),
      Self::EventLoop(source) => write!(f, "the event loop failed: {source}"),
      Self::CreateWindow(source) => write!(f, "the window could not be created: {source}"),
      Self::CursorGrab(source) => write!(f, "the cursor could not be grabbed: {source}"),
      Self::Argument(message) => write!(f, "bad argument: {message}"),
    }
  }
}

impl std::error::Error for ProbeError {}
