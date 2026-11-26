//! What a part of a model is painted with.

use rules::color::{Rgb, srgb_to_linear};

use super::surface::Surface;
use super::wind::Wind;

/// The colour, surface and movement of one part of a model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
  /// Colour in linear light, 0–1 a channel.
  pub color: Rgb,
  /// What the part is made of.
  pub surface: Surface,
  /// How much darker a face is when it looks straight down than when it looks straight
  /// up, 0–1: the light a crown or a rock blocks from its own underside. The browser
  /// version's `shade` of `renderer/models/paint.js`, read from the way a face looks
  /// instead of from its height in the part.
  pub shade: f64,
  /// How far the colour wanders from corner to corner, as a share of itself, 0–1: the
  /// mottling of rock, bark and old plaster.
  pub mottle: f64,
  /// How the wind moves the part.
  pub wind: Wind,
}

impl Paint {
  /// A paint of one even colour that does not move. `srgb` is the colour as three sRGB
  /// bytes, the `#rrggbb` the browser version's palettes are written in.
  #[must_use]
  pub fn new(srgb: [u8; 3], surface: Surface) -> Self {
    Self::linear(srgb_to_linear(srgb), surface)
  }

  /// A paint from a colour already in linear light.
  #[must_use]
  pub fn linear(color: Rgb, surface: Surface) -> Self {
    Self {
      color,
      surface,
      shade: 0.0,
      mottle: 0.0,
      wind: Wind::Still,
    }
  }

  /// The same paint with its underside darkened by `shade`, 0–1.
  #[must_use]
  pub fn shaded(self, shade: f64) -> Self {
    Self { shade, ..self }
  }

  /// The same paint with its colour wandering by `mottle`, 0–1.
  #[must_use]
  pub fn mottled(self, mottle: f64) -> Self {
    Self { mottle, ..self }
  }

  /// The same paint, moved by the wind.
  #[must_use]
  pub fn blown(self, wind: Wind) -> Self {
    Self { wind, ..self }
  }

  /// The same paint, brighter or darker by `factor`.
  #[must_use]
  pub fn toned(self, factor: f64) -> Self {
    Self {
      color: rules::color::scale(self.color, factor),
      ..self
    }
  }

  /// The same paint on another surface.
  #[must_use]
  pub fn on(self, surface: Surface) -> Self {
    Self { surface, ..self }
  }
}
