//! A built-in font of digits, enough to show a frame time without a text-rendering library.

/// Cells across one glyph.
pub(crate) const GLYPH_COLUMNS: u32 = 3;

/// Cells down one glyph.
pub(crate) const GLYPH_ROWS: u32 = 5;

/// One glyph as its rows from the top, each row's cells written left to right as the three
/// low bits of a number, 1 for a lit cell.
type GlyphRows = [u8; GLYPH_ROWS as usize];

/// The digits 0 to 9.
const DIGITS: [GlyphRows; 10] = [
  [0b111, 0b101, 0b101, 0b101, 0b111],
  [0b010, 0b110, 0b010, 0b010, 0b111],
  [0b111, 0b001, 0b111, 0b100, 0b111],
  [0b111, 0b001, 0b111, 0b001, 0b111],
  [0b101, 0b101, 0b111, 0b001, 0b001],
  [0b111, 0b100, 0b111, 0b001, 0b111],
  [0b111, 0b100, 0b111, 0b101, 0b111],
  [0b111, 0b001, 0b001, 0b001, 0b001],
  [0b111, 0b101, 0b111, 0b101, 0b111],
  [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// The decimal point.
const POINT: GlyphRows = [0b000, 0b000, 0b000, 0b000, 0b010];

/// Packs a glyph's rows into the form the shader reads: bit `row * GLYPH_COLUMNS + column`
/// is 1 for a lit cell, with row 0 at the top and column 0 at the left.
fn pack(rows: GlyphRows) -> u32 {
  let mut bits = 0;

  for (row, cells) in (0..GLYPH_ROWS).zip(rows) {
    for column in 0..GLYPH_COLUMNS {
      // The row is written with its left cell in the highest of its bits.
      let lit = (u32::from(cells) >> (GLYPH_COLUMNS - 1 - column)) & 1;

      bits |= lit << (row * GLYPH_COLUMNS + column);
    }
  }

  bits
}

/// The lit cells of a character: bit `row * 3 + column` is 1 for a lit cell, with row 0 at the
/// top of the glyph's five rows and column 0 at the left of its three columns. The font has
/// the digits and the decimal point; any other character, a space included, is `None` and is
/// shown as a blank.
#[must_use]
pub fn glyph_bits(character: char) -> Option<u32> {
  let rows = match character {
    '.' => POINT,
    _ => {
      let digit = usize::try_from(character.to_digit(10)?).ok()?;

      *DIGITS.get(digit)?
    }
  };

  Some(pack(rows))
}
