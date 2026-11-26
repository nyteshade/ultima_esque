//! The overlay's font and layout.

use render::{glyph_bits, layout_text};

/// Lit cells of each digit in the built-in 3 by 5 font, 0 to 9, counted from its drawing.
const LIT_CELLS: [u32; 10] = [12, 8, 11, 11, 9, 11, 12, 7, 13, 12];

#[test]
fn every_digit_has_a_glyph_of_its_own() {
  let glyphs: Vec<u32> = ('0'..='9')
    .map(|digit| glyph_bits(digit).unwrap())
    .collect();

  for (glyph, lit) in glyphs.iter().zip(LIT_CELLS) {
    assert_eq!(glyph.count_ones(), lit);
    assert!(*glyph < 1 << 15, "a glyph has 15 cells");
  }

  for (position, glyph) in glyphs.iter().enumerate() {
    assert!(!glyphs[..position].contains(glyph), "two digits look alike");
  }
}

#[test]
fn a_glyphs_bits_run_left_to_right_then_top_to_bottom() {
  // 7 is a full top row and then the right-hand cell of each row below.
  let expected = 0b100_100_100_100_111;

  assert_eq!(glyph_bits('7'), Some(expected));
  // The decimal point is the middle cell of the bottom row: row 4, column 1.
  assert_eq!(glyph_bits('.'), Some(1 << 13));
  assert_eq!(glyph_bits(' '), None);
  assert_eq!(glyph_bits('m'), None);
}

#[test]
fn text_is_laid_out_in_rows_from_the_top_left_and_scales_with_the_picture() {
  let glyphs = layout_text(&["8.33", "120"], 2234);

  assert_eq!(glyphs.len(), 7);
  // 2234 pixels over 50 lines of 6 cells is 7 whole pixels a cell.
  assert!(
    glyphs
      .iter()
      .all(|glyph| glyph.cell.to_bits() == 7.0_f32.to_bits())
  );
  assert_eq!(glyphs[0].origin, [14.0, 14.0]);
  // Each character advances 4 cells; each line 6.
  assert_eq!(glyphs[1].origin, [42.0, 14.0]);
  assert_eq!(glyphs[4].origin, [14.0, 56.0]);
  assert_eq!(glyphs[0].bits, glyph_bits('8').unwrap());
  assert_eq!(glyphs[1].bits, glyph_bits('.').unwrap());

  let small = layout_text(&["1"], 100);

  assert_eq!(small[0].cell.to_bits(), 1.0_f32.to_bits());
}

#[test]
fn characters_the_font_lacks_are_blanks_and_the_text_stops_at_32_characters() {
  let glyphs = layout_text(&["1 x2"], 1080);
  let long = layout_text(&["0123456789012345678901234567890123456789", "1"], 1080);

  assert_eq!(glyphs.len(), 4);
  assert_eq!(glyphs[1].bits, 0);
  assert_eq!(glyphs[2].bits, 0);
  assert_eq!(glyphs[3].bits, glyph_bits('2').unwrap());
  assert_eq!(long.len(), 32);
  assert!(layout_text(&[], 1080).is_empty());
}
