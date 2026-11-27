//! The overlay's font and how panels of text are laid out.

use render::{
  OverlayQuad, PanelCorner, PanelStyle, TextPanel, font_characters, glyph_bits, layout_panels,
  missing_glyph_bits,
};

/// Cells across and down one glyph, and the bit of one cell.
const COLUMNS: u32 = 5;
/// See [`COLUMNS`].
const ROWS: u32 = 9;

/// The cell at `column`, `row` of a glyph, as a bit.
fn cell(column: u32, row: u32) -> u64 {
  1 << (row * COLUMNS + column)
}

/// A readout in the top-left corner.
fn readout(lines: &[&str]) -> TextPanel {
  TextPanel {
    lines: lines.iter().map(|line| (*line).to_owned()).collect(),
    corner: PanelCorner::TopLeft,
    style: PanelStyle::Readout,
  }
}

/// The characters of `quads`, leaving out the plates.
fn characters(quads: &[OverlayQuad]) -> Vec<&OverlayQuad> {
  quads.iter().filter(|quad| quad.is_character()).collect()
}

#[test]
fn every_printable_ascii_character_has_a_glyph_and_no_two_look_alike_but_the_dashes() {
  let printable: Vec<char> = (' '..='~').collect();
  let mut seen: Vec<(char, u64)> = Vec::new();

  for character in font_characters() {
    let bits = glyph_bits(character).unwrap_or_else(|| panic!("{character:?} is not drawn right"));

    assert!(
      bits < 1 << (COLUMNS * ROWS),
      "{character:?} has cells outside 5 by 9"
    );
    assert!(
      !seen.iter().any(|(other, _)| *other == character),
      "{character:?} twice"
    );

    if let Some((other, _)) = seen
      .iter()
      .find(|(_, other_bits)| *other_bits == bits && bits != 0)
    {
      // The en and em dash are drawn the same: five cells is the widest a glyph can be.
      assert!(
        matches!((*other, character), ('–', '—')),
        "{other:?} and {character:?} look alike"
      );
    }

    seen.push((character, bits));
  }

  for character in &printable {
    assert!(
      glyph_bits(*character).is_some(),
      "no glyph for {character:?}"
    );
  }

  // The 95 printable ASCII characters, the HUD's middle dot and chevron, and five marks.
  assert_eq!(seen.len(), 102);
  assert_eq!(glyph_bits(' '), Some(0));
  assert_eq!(glyph_bits('é'), None);
  assert!(missing_glyph_bits() != 0);
}

#[test]
fn a_glyphs_bits_run_left_to_right_then_top_to_bottom_with_descenders_below_the_baseline() {
  // T is a full top row and the middle column down to the baseline, row 6.
  let t: u64 = (0..COLUMNS).map(|column| cell(column, 0)).sum::<u64>()
    + (1..7).map(|row| cell(2, row)).sum::<u64>();

  assert_eq!(glyph_bits('T'), Some(t));

  // Capitals and digits stand on the baseline and never reach below it; g, j, p, q and y
  // hang below it.
  let below = (7..ROWS)
    .flat_map(|row| (0..COLUMNS).map(move |column| cell(column, row)))
    .sum::<u64>();

  for character in ('A'..='Z').chain('0'..='9') {
    assert_eq!(glyph_bits(character).unwrap() & below, 0, "{character:?}");
  }

  for character in ['g', 'j', 'p', 'q', 'y'] {
    assert!(glyph_bits(character).unwrap() & below != 0, "{character:?}");
  }
}

#[test]
fn a_readout_is_laid_out_as_the_browsers_page_lays_it_out_at_the_displays_scale() {
  let quads = layout_panels(&[readout(&["tile 12", "", "Ab"])], 3456, 2234, 2.0);
  let plate = quads[0];
  let glyphs = characters(&quads);

  // At scale 2 a cell is 3 pixels (18 px lines of 12 cells), 12 px from the edges is 24.
  assert!(!plate.is_character());
  assert_eq!(plate.rect[0].to_bits(), 24.0_f32.to_bits());
  assert_eq!(plate.rect[1].to_bits(), 24.0_f32.to_bits());
  // Seven characters, 6 cells apart, less the last one's space; padded 12 px either side.
  assert_eq!(
    plate.rect[2].to_bits(),
    (7.0_f32 * 18.0 - 3.0 + 48.0).to_bits()
  );
  // Three lines of 36 pixels, the blank one included; padded 10 px above and below.
  assert_eq!(plate.rect[3].to_bits(), (3.0_f32 * 36.0 + 40.0).to_bits());
  assert_eq!(plate.radius.to_bits(), 16.0_f32.to_bits());
  assert!(plate.color[3] > 0.7 && plate.color[3] < 0.73);

  // Spaces have no quad: "tile", "12", then "Ab" two lines down.
  assert_eq!(glyphs.len(), 8);
  assert_eq!(glyphs[0].rect, [48.0, 50.0, 15.0, 27.0]);
  assert_eq!(
    glyphs[4].rect[0].to_bits(),
    (48.0_f32 + 5.0 * 18.0).to_bits()
  );
  assert_eq!(
    glyphs[6].rect[1].to_bits(),
    (50.0_f32 + 2.0 * 36.0).to_bits()
  );
  assert_eq!(glyphs[6].glyph(), glyph_bits('A').unwrap());
  assert!(
    glyphs
      .iter()
      .all(|glyph| glyph.cell.to_bits() == 3.0_f32.to_bits())
  );

  // On a display of scale 1 a cell is 1.5 CSS pixels, rounded to 2 whole pixels.
  let small = layout_panels(&[readout(&["1"])], 800, 600, 1.0);

  assert_eq!(characters(&small)[0].cell.to_bits(), 2.0_f32.to_bits());
}

#[test]
fn panels_stand_in_their_corners_and_the_help_line_wraps_to_the_picture() {
  let help = TextPanel {
    lines: vec!["one two three four five six seven eight nine ten".to_owned()],
    corner: PanelCorner::BottomLeft,
    style: PanelStyle::Help,
  };
  let right = TextPanel {
    lines: vec!["60 Hz".to_owned()],
    corner: PanelCorner::TopRight,
    style: PanelStyle::Readout,
  };
  // 400 pixels at scale 1: room for (400 - 2 * (12 + 10)) / 12 = 29 characters a line.
  let quads = layout_panels(&[help, right], 400, 300, 1.0);
  let plates: Vec<&OverlayQuad> = quads.iter().filter(|quad| !quad.is_character()).collect();
  let [help_plate, right_plate] = [plates[0], plates[1]];

  // Two lines of 24 pixels, padded 6 above and below, standing 12 above the bottom.
  assert_eq!(
    help_plate.rect[3].to_bits(),
    (2.0_f32 * 24.0 + 12.0).to_bits()
  );
  assert_eq!(
    (help_plate.rect[1] + help_plate.rect[3]).to_bits(),
    288.0_f32.to_bits()
  );
  assert!(help_plate.rect[2] <= 400.0 - 24.0);
  // Its right edge 12 pixels in from the picture's.
  assert_eq!(
    (right_plate.rect[0] + right_plate.rect[2]).to_bits(),
    388.0_f32.to_bits()
  );
  assert_eq!(right_plate.rect[1].to_bits(), 12.0_f32.to_bits());
}

#[test]
fn a_character_the_font_lacks_is_a_hollow_box_and_an_empty_panel_shows_nothing() {
  let quads = layout_panels(&[readout(&["é"])], 1920, 1080, 2.0);

  assert_eq!(characters(&quads)[0].glyph(), missing_glyph_bits());
  assert!(layout_panels(&[readout(&["", ""])], 1920, 1080, 2.0).is_empty());
  assert!(layout_panels(&[], 1920, 1080, 2.0).is_empty());
}
