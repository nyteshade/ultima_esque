//! The overlay's built-in font: a 5 by 9 cell bitmap of each character, made from the
//! drawings in `glyph_art.rs`, so that text needs no font file and no text-rendering library.

use super::glyph_art::{GLYPH_ART, MISSING_ART};

/// Cells across one glyph.
pub(crate) const GLYPH_COLUMNS: u32 = 5;

/// Cells down one glyph: seven standing on the baseline and two of descender below it.
pub(crate) const GLYPH_ROWS: u32 = 9;

/// How a lit cell is written in a drawing.
const LIT: char = '#';

/// How a dark cell is written in a drawing.
const DARK: char = '.';

/// What separates one row of a drawing from the next.
const ROW_BREAK: char = '|';

/// The cells of a drawing as bits, or `None` if it is not a drawing of at most
/// [`GLYPH_ROWS`] rows of [`GLYPH_COLUMNS`] cells each, written in [`LIT`] and [`DARK`].
fn cells_of(art: &str) -> Option<u64> {
  let mut bits = 0_u64;

  if art.is_empty() {
    return Some(bits);
  }

  for (row, cells) in (0_u32..).zip(art.split(ROW_BREAK)) {
    if row >= GLYPH_ROWS || cells.chars().count() != GLYPH_COLUMNS as usize {
      return None;
    }

    for (column, cell) in (0_u32..).zip(cells.chars()) {
      match cell {
        LIT => bits |= 1 << (row * GLYPH_COLUMNS + column),
        DARK => {}
        _ => return None,
      }
    }
  }

  Some(bits)
}

/// The lit cells of a character: bit `row * 5 + column` is 1 for a lit cell, with row 0 at
/// the top of the glyph's nine rows (the seventh, row 6, is the one that stands on the
/// baseline) and column 0 at the left of its five. A space is all dark. `None` for a
/// character the font does not have; [`missing_glyph_bits`] is what is drawn for one.
#[must_use]
pub fn glyph_bits(character: char) -> Option<u64> {
  GLYPH_ART
    .iter()
    .find(|(drawn, _)| *drawn == character)
    .and_then(|(_, art)| cells_of(art))
}

/// The lit cells drawn for a character the font does not have: a hollow box as tall as a
/// capital, in the form [`glyph_bits`] gives.
#[must_use]
pub fn missing_glyph_bits() -> u64 {
  cells_of(MISSING_ART).unwrap_or(0)
}

/// Every character the font has, in the order of its table.
pub fn font_characters() -> impl Iterator<Item = char> {
  GLYPH_ART.iter().map(|(character, _)| *character)
}
