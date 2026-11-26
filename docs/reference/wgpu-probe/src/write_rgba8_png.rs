//! Write pixels as a PNG file.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::probe_error::ProbeError;

/// Write tightly packed 8-bit RGBA rows, top row first, as a PNG at `path`.
///
/// `rgba` holds `width * height * 4` bytes, taken to be sRGB-encoded, which is what an
/// `Rgba8UnormSrgb` render target holds.
///
/// # Errors
/// [`ProbeError::CreateFile`] if the file cannot be created, or [`ProbeError::WritePng`] if the
/// encoder rejects the data (for example `rgba` is the wrong length) or a write fails.
pub fn write_rgba8_png(
  path: &Path,
  width: u32,
  height: u32,
  rgba: &[u8],
) -> Result<(), ProbeError> {
  let file = File::create(path).map_err(|source| ProbeError::CreateFile {
    path: path.to_path_buf(),
    source,
  })?;
  let write_error = |source| ProbeError::WritePng {
    path: path.to_path_buf(),
    source,
  };

  let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
  encoder.set_color(png::ColorType::Rgba);
  encoder.set_depth(png::BitDepth::Eight);
  let mut writer = encoder.write_header().map_err(write_error)?;
  writer.write_image_data(rgba).map_err(write_error)?;
  writer.finish().map_err(write_error)
}
