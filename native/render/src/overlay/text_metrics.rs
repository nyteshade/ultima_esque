//! How large text is drawn on a display of a given scale.

use super::glyph_font::GLYPH_COLUMNS;

/// Height of one line of text, in CSS pixels (points, on a Mac). Same value as the
/// `12px/1.5` font of `#hud` and `#help` in `renderer/index.html`: 12 px type on a line
/// one and a half times as tall.
const LINE_CSS_PIXELS: f64 = 18.0;

/// Cells down one line: the glyph's nine and three of space between lines. A cell is then
/// 1.5 CSS pixels, three whole pixels on a display of scale 2.
pub(crate) const LINE_CELLS: u32 = 12;

/// Cells of the line's space above the glyph's top row, so that a capital stands in the
/// middle of its line and the descenders take the space below.
pub(crate) const GLYPH_TOP_CELLS: u32 = 2;

/// Cells from one character's left edge to the next's: its five and one of space.
pub(crate) const ADVANCE_CELLS: u32 = GLYPH_COLUMNS + 1;

/// Space between a panel and the picture's edges, in CSS pixels. Same value as the
/// `top: 12px; left: 12px` and `bottom: 12px` of `#hud` and `#help`.
const EDGE_CSS_PIXELS: f64 = 12.0;

/// Radius of a plate's rounded corners, in CSS pixels. Same value as `border-radius: 8px`.
const RADIUS_CSS_PIXELS: f64 = 8.0;

/// The sizes text is drawn at on one display, in whole pixels so the cells stay crisp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TextMetrics {
  /// Side of one cell of a glyph.
  pub(crate) cell: u32,
  /// Space between a panel and the picture's edges.
  pub(crate) edge: u32,
  /// Radius of a plate's corners.
  pub(crate) radius: u32,
  /// The display's scale: pixels per CSS pixel.
  scale: f64,
}

impl TextMetrics {
  /// The sizes for a display of `scale` pixels per CSS pixel (2 on a Retina display, 1 on
  /// most others). A scale that is not a number above zero is taken as 1.
  pub(crate) fn for_scale(scale: f64) -> Self {
    let scale = if scale.is_finite() && scale > 0.0 {
      scale
    } else {
      1.0
    };

    Self {
      // Never below one pixel a cell, so the text never vanishes.
      cell: Self::pixels(LINE_CSS_PIXELS / f64::from(LINE_CELLS) * scale).max(1),
      edge: Self::pixels(EDGE_CSS_PIXELS * scale),
      radius: Self::pixels(RADIUS_CSS_PIXELS * scale),
      scale,
    }
  }

  /// A length in CSS pixels, in whole pixels of this display.
  pub(crate) fn css(&self, css_pixels: f64) -> u32 {
    Self::pixels(css_pixels * self.scale)
  }

  /// A length in pixels, rounded to the nearest whole pixel. The cast saturates: a length
  /// below zero, or not a number, is no length.
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a whole number of pixels, zero or more, far below u32::MAX on any display"
  )]
  fn pixels(length: f64) -> u32 {
    length.round() as u32
  }
}
