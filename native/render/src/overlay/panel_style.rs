//! How a panel of text looks: the two panels of the browser version's page.

use rules::color::srgb_to_linear;

use crate::narrow::narrow;

/// The colour of both panels' plates, as sRGB bytes. Same value as the `rgb(16 22 30 / …)`
/// backgrounds of `#hud` and `#help` in `renderer/index.html`.
const PLATE_SRGB: [u8; 3] = [16, 22, 30];

/// How opaque the readout's plate is, 0–1. Same value as the `72%` of `#hud`.
const READOUT_PLATE_OPACITY: f64 = 0.72;

/// How opaque the help line's plate is, 0–1. Same value as the `60%` of `#help`.
const HELP_PLATE_OPACITY: f64 = 0.6;

/// The readout's ink, as sRGB bytes. Same value as `color: #eef3f8` of `#hud`.
const READOUT_INK_SRGB: [u8; 3] = [0xee, 0xf3, 0xf8];

/// The help line's ink, as sRGB bytes. Same value as `color: #d5dee8` of `#help`.
const HELP_INK_SRGB: [u8; 3] = [0xd5, 0xde, 0xe8];

/// Space between the readout's plate and its text across and down, in CSS pixels. Same
/// values as `padding: 10px 12px` of `#hud`.
const READOUT_PADDING_CSS: (f64, f64) = (12.0, 10.0);

/// The same for the help line. Same values as `padding: 6px 10px` of `#help`.
const HELP_PADDING_CSS: (f64, f64) = (10.0, 6.0);

/// Ink is drawn fully opaque, as the page draws its text.
const INK_OPACITY: f32 = 1.0;

/// Which of the browser version's two panels a panel of text looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelStyle {
  /// The readout (`#hud`): place, position, terrain, speed and frame time, line for line
  /// as written, never wrapped.
  Readout,
  /// The help line (`#help`): the keys, wrapped at spaces to fit the picture's width.
  Help,
}

impl PanelStyle {
  /// The plate's linear red, green and blue and how opaque it is.
  #[must_use]
  pub fn plate(self) -> [f32; 4] {
    let [red, green, blue] = srgb_to_linear(PLATE_SRGB).map(narrow);
    let opacity = match self {
      Self::Readout => READOUT_PLATE_OPACITY,
      Self::Help => HELP_PLATE_OPACITY,
    };

    [red, green, blue, narrow(opacity)]
  }

  /// The ink's linear red, green and blue, fully opaque.
  #[must_use]
  pub fn ink(self) -> [f32; 4] {
    let ink = match self {
      Self::Readout => READOUT_INK_SRGB,
      Self::Help => HELP_INK_SRGB,
    };
    let [red, green, blue] = srgb_to_linear(ink).map(narrow);

    [red, green, blue, INK_OPACITY]
  }

  /// Space between the plate's edge and the text, across and down, in CSS pixels.
  #[must_use]
  pub fn padding_css(self) -> (f64, f64) {
    match self {
      Self::Readout => READOUT_PADDING_CSS,
      Self::Help => HELP_PADDING_CSS,
    }
  }

  /// Whether lines too long for the picture are wrapped at spaces: the help line is, as a
  /// page wraps a paragraph; the readout is written line for line (`white-space: pre`).
  #[must_use]
  pub fn wraps(self) -> bool {
    matches!(self, Self::Help)
  }
}
