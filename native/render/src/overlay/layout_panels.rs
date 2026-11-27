//! Where each panel of text, and each character on it, goes on screen.

use super::glyph_font::{GLYPH_COLUMNS, GLYPH_ROWS, glyph_bits, missing_glyph_bits};
use super::overlay_quad::OverlayQuad;
use super::panel_corner::PanelCorner;
use super::text_metrics::{ADVANCE_CELLS, GLYPH_TOP_CELLS, LINE_CELLS, TextMetrics};
use super::text_panel::TextPanel;
use crate::narrow::narrow;

/// What separates the words a wrapped line is broken between.
const WORD_BREAK: char = ' ';

/// One rectangle in whole pixels: left, top, width and height.
type PixelRect = [u32; 4];

/// The quad of a rectangle in whole pixels.
fn quad(rect: PixelRect, color: [f32; 4], cell: u32, radius: u32, bits: u64) -> OverlayQuad {
  // The low and high halves of the glyph's 45 bits; the cast keeps exactly the low half.
  #[expect(
    clippy::cast_possible_truncation,
    reason = "the low 32 bits are wanted, the high ones go in the second word"
  )]
  let low = bits as u32;
  let high = u32::try_from(bits >> u32::BITS).unwrap_or(0);

  OverlayQuad {
    rect: rect.map(|pixels| narrow(f64::from(pixels))),
    color,
    cell: narrow(f64::from(cell)),
    radius: narrow(f64::from(radius)),
    bits: [low, high],
  }
}

/// `line` broken at spaces into lines of at most `columns` characters; a word longer than
/// that is broken where the line is full. An empty line stays one empty line.
fn wrapped(line: &str, columns: usize) -> Vec<String> {
  let columns = columns.max(1);
  let mut lines = Vec::new();
  let mut current = String::new();

  for word in line.split(WORD_BREAK).filter(|word| !word.is_empty()) {
    let mut word: Vec<char> = word.chars().collect();
    let used = current.chars().count();

    if used > 0 && used + 1 + word.len() > columns {
      lines.push(std::mem::take(&mut current));
    }

    while word.len() > columns {
      let rest = word.split_off(columns);

      if !current.is_empty() {
        lines.push(std::mem::take(&mut current));
      }

      lines.push(word.into_iter().collect());
      word = rest;
    }

    if !current.is_empty() {
      current.push(WORD_BREAK);
    }

    current.extend(word);
  }

  lines.push(current);

  lines
}

/// Lays out panels of text over a picture `width` by `height` pixels on a display of
/// `scale` pixels per CSS pixel (2 on a Retina display), as the browser version's page lays
/// out its readout and help line: 12 px type on 18 px lines, padded, on rounded plates 12 px
/// in from the picture's edges. Returns each panel's plate followed by its characters, in
/// the order given; spaces have no quad of their own. A character the font lacks is drawn
/// as a hollow box. A panel with nothing to show has no quads.
#[must_use]
pub fn layout_panels(
  panels: &[TextPanel],
  width: u32,
  height: u32,
  scale: f64,
) -> Vec<OverlayQuad> {
  let metrics = TextMetrics::for_scale(scale);
  let cell = metrics.cell;
  let advance = ADVANCE_CELLS * cell;
  let line_height = LINE_CELLS * cell;
  let mut quads = Vec::new();

  for panel in panels {
    if panel.lines.iter().all(String::is_empty) {
      continue;
    }

    let (padding_across, padding_down) = panel.style.padding_css();
    let (pad_x, pad_y) = (metrics.css(padding_across), metrics.css(padding_down));
    let lines: Vec<String> = if panel.style.wraps() {
      let room = width.saturating_sub(2 * (metrics.edge + pad_x)) / advance.max(1);
      let columns = usize::try_from(room).unwrap_or(usize::MAX);

      panel
        .lines
        .iter()
        .flat_map(|line| wrapped(line, columns))
        .collect()
    } else {
      panel.lines.clone()
    };
    let columns = lines
      .iter()
      .map(|line| line.chars().count())
      .max()
      .unwrap_or(0);
    let columns = u32::try_from(columns).unwrap_or(u32::MAX);
    let rows = u32::try_from(lines.len()).unwrap_or(u32::MAX);
    // The last character's space after it is not part of the text's width.
    let text_width = (columns * advance).saturating_sub(cell);
    let plate_width = text_width + 2 * pad_x;
    let plate_height = rows * line_height + 2 * pad_y;
    let (left, top) = match panel.corner {
      PanelCorner::TopLeft => (metrics.edge, metrics.edge),
      PanelCorner::TopRight => (
        width.saturating_sub(metrics.edge + plate_width),
        metrics.edge,
      ),
      PanelCorner::BottomLeft => (
        metrics.edge,
        height.saturating_sub(metrics.edge + plate_height),
      ),
    };
    let ink = panel.style.ink();

    quads.push(quad(
      [left, top, plate_width, plate_height],
      panel.style.plate(),
      0,
      metrics.radius,
      0,
    ));

    for (row, line) in (0_u32..).zip(&lines) {
      for (column, character) in (0_u32..).zip(line.chars()) {
        if character == WORD_BREAK {
          continue;
        }

        quads.push(quad(
          [
            left + pad_x + column * advance,
            top + pad_y + row * line_height + GLYPH_TOP_CELLS * cell,
            GLYPH_COLUMNS * cell,
            GLYPH_ROWS * cell,
          ],
          ink,
          cell,
          0,
          glyph_bits(character).unwrap_or_else(missing_glyph_bits),
        ));
      }
    }
  }

  quads
}
