//! Write pixels as a PNG file.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::render_error::RenderError;

/// Write tightly packed 8-bit RGBA rows, top row first, as a PNG at `path`.
///
/// `rgba` holds `width * height * 4` bytes, taken to be sRGB-encoded, which is what an
/// `Rgba8UnormSrgb` render target holds. Data of any other length is refused by the encoder
/// and comes back as [`RenderError::WritePng`].
pub(crate) fn write_rgba8_png(
  path: &Path,
  width: u32,
  height: u32,
  rgba: &[u8],
) -> Result<(), RenderError> {
  let file = File::create(path).map_err(|source| RenderError::CreateFile {
    path: path.to_path_buf(),
    source,
  })?;
  let write_error = |source| RenderError::WritePng {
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
