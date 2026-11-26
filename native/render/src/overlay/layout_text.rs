//! Where each character of some lines of text goes on screen.

use super::digit_font::{GLYPH_COLUMNS, GLYPH_ROWS, glyph_bits};
use super::glyph_instance::GlyphInstance;
use crate::narrow::narrow;

/// Cells of dark plate round each glyph, on every side. One cell keeps neighbouring digits
/// apart and gives the figures an edge against a bright sky.
pub(crate) const GLYPH_MARGIN: u32 = 1;

/// How many lines of text would fill the picture's height. Text is sized from this, so it
/// takes the same share of a small screenshot as of a large display: about the density of a
/// terminal window.
const LINES_PER_PICTURE: u32 = 50;

/// Gap between the picture's top-left corner and the text, in cells.
const EDGE_GAP_CELLS: u32 = 2;

/// The most characters the overlay shows. Two lines of eight (a frame time such as `16.67` and
/// a frame rate such as `120`, with room to spare) are 16; the buffer is sized for this.
pub(crate) const MOST_GLYPHS: usize = 32;

/// Lays out lines of text from the picture's top-left corner, one line under another, for a
/// picture `picture_height` pixels tall. Returns one instance per character, in reading
/// order, at most 32; characters the font lacks become blanks.
#[must_use]
pub fn layout_text(lines: &[&str], picture_height: u32) -> Vec<GlyphInstance> {
  let line_cells = GLYPH_ROWS + GLYPH_MARGIN;
  let advance_cells = GLYPH_COLUMNS + GLYPH_MARGIN;
  // Whole pixels per cell, so the cells are crisp; at least one, so the text never vanishes.
  let cell = f64::from((picture_height / (LINES_PER_PICTURE * line_cells)).max(1));
  let mut glyphs = Vec::new();

  for (row, line) in (0u32..).zip(lines) {
    for (column, character) in (0u32..).zip(line.chars()) {
      if glyphs.len() == MOST_GLYPHS {
        return glyphs;
      }

      glyphs.push(GlyphInstance {
        origin: [
          narrow(f64::from(EDGE_GAP_CELLS + column * advance_cells) * cell),
          narrow(f64::from(EDGE_GAP_CELLS + row * line_cells) * cell),
        ],
        cell: narrow(cell),
        bits: glyph_bits(character).unwrap_or(0),
      });
    }
  }

  glyphs
}
