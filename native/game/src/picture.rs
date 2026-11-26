//! One frame as it was drawn, as plain bytes.

/// One frame as it was drawn, read back from the GPU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
  /// How many pixels wide it is.
  pub width: u32,
  /// How many pixels high it is.
  pub height: u32,
  /// Four bytes a pixel (red, green, blue, opacity, encoded as a PNG stores them),
  /// `width * 4` bytes a row, top row first.
  pub pixels: Vec<u8>,
}

impl Picture {
  /// The red, green and blue of the pixel `across` from the left and `down` from the top, each
  /// 0–255, or `None` outside the picture.
  #[must_use]
  pub fn color_at(&self, across: u32, down: u32) -> Option<[u8; 3]> {
    if across >= self.width || down >= self.height {
      return None;
    }

    let first = (usize::try_from(down).ok()? * usize::try_from(self.width).ok()?
      + usize::try_from(across).ok()?)
      * BYTES_PER_PIXEL;
    let [red, green, blue] = self.pixels.get(first..first + 3)?.try_into().ok()?;

    Some([red, green, blue])
  }
}

/// Bytes of one pixel of a [`Picture`]: red, green, blue and opacity.
const BYTES_PER_PIXEL: usize = 4;
