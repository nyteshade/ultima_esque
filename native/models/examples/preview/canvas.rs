//! A finished picture as display bytes: developed from a lit picture, tiled into a
//! sheet, marked, and written out.

use std::thread;

use crate::light::Light;
use crate::number::{to_f64, to_usize};
use crate::picture::Picture;
use crate::png;

/// The exponent that takes linear light to what a screen expects: one over the usual
/// display gamma of 2.2.
const DISPLAY_EXPONENT: f64 = 1.0 / 2.2;

/// The largest value of a colour byte.
const BYTE_MAX: f64 = 255.0;

/// The most threads a picture is lit on: two, the same cap the owner set on builds, since
/// the machine the library is built on is shared with other work.
const MOST_THREADS: usize = 2;

/// Side of one of the small squares that number a panel of a sheet, in pixels.
const PIP: usize = 10;

/// Colour of the squares that number a panel: near black.
const PIP_COLOR: [u8; 3] = [0x18, 0x18, 0x18];

/// A picture as display bytes: red, green and blue per pixel, row by row from the top.
pub(crate) struct Canvas {
  /// Width, in pixels.
  width: usize,
  /// Height, in pixels.
  height: usize,
  /// Three bytes a pixel.
  bytes: Vec<u8>,
}

impl Canvas {
  /// Lights `picture` and shrinks it by `factor` each way, averaging the pixels that
  /// merge, which smooths its edges.
  pub(crate) fn developed(picture: &Picture, light: &Light, factor: usize) -> Self {
    let (wide, tall) = (picture.camera.width, picture.camera.height);
    let (width, height) = (wide / factor, tall / factor);
    let threads = thread::available_parallelism()
      .map_or(1, usize::from)
      .min(MOST_THREADS);
    let rows_each = height.div_ceil(threads).max(1);
    let mut bytes = vec![0_u8; width * height * 3];

    thread::scope(|scope| {
      for (band, part) in bytes.chunks_mut(rows_each * width * 3).enumerate() {
        scope.spawn(move || {
          for (at, pixel) in part.chunks_mut(3).enumerate() {
            let (row, column) = (band * rows_each + at / width, at % width);
            let mut sum = [0.0; 3];

            for down in 0..factor {
              for across in 0..factor {
                let lit = light.color(
                  picture,
                  (row * factor + down) * wide + column * factor + across,
                );

                for channel in 0..3 {
                  sum[channel] += lit[channel].clamp(0.0, 1.0);
                }
              }
            }

            for (channel, byte) in pixel.iter_mut().enumerate() {
              let mean = sum[channel] / to_f64(factor * factor);
              let shown = to_usize((mean.powf(DISPLAY_EXPONENT) * BYTE_MAX).round());

              *byte = u8::try_from(shown).unwrap_or(u8::MAX);
            }
          }
        });
      }
    });

    Self {
      width,
      height,
      bytes,
    }
  }

  /// The same picture with `count` small dark squares in its top left corner: how the
  /// panels of a sheet are numbered, there being no lettering.
  pub(crate) fn marked(mut self, count: usize) -> Self {
    for pip in 0..count {
      for row in PIP..(2 * PIP).min(self.height) {
        for column in (PIP + pip * 2 * PIP)..(2 * PIP + pip * 2 * PIP).min(self.width) {
          let at = (row * self.width + column) * 3;

          self.bytes[at..at + 3].copy_from_slice(&PIP_COLOR);
        }
      }
    }

    self
  }

  /// Panels of one size laid out left to right, top to bottom, `columns` to a row.
  pub(crate) fn tiled(panels: &[Self], columns: usize) -> Self {
    let (width, height) = panels
      .first()
      .map_or((0, 0), |panel| (panel.width, panel.height));
    let columns = columns.max(1);
    let rows = panels.len().div_ceil(columns);
    let mut sheet = Self {
      width: width * columns,
      height: height * rows,
      bytes: vec![u8::MAX; width * columns * height * rows * 3],
    };

    for (at, panel) in panels.iter().enumerate() {
      let (left, top) = ((at % columns) * width, (at / columns) * height);

      for row in 0..height.min(panel.height) {
        let from = row * panel.width * 3;
        let to = ((top + row) * sheet.width + left) * 3;
        let run = width.min(panel.width) * 3;

        sheet.bytes[to..to + run].copy_from_slice(&panel.bytes[from..from + run]);
      }
    }

    sheet
  }

  /// The picture as the bytes of a PNG file.
  pub(crate) fn png(&self) -> Vec<u8> {
    png::png(
      u32::try_from(self.width).unwrap_or(0),
      u32::try_from(self.height).unwrap_or(0),
      &self.bytes,
    )
  }
}
