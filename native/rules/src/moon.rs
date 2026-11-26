//! The face of the moon at a phase: which half is lit and how far the shadow's edge bulges
//! across it. Mirrors `createMoonFace` in `renderer/moon.js`, which paints it.

use std::f64::consts::PI;

use world::js_number::cos;

/// A full turn is this many times pi, in radians. Same value as `Math.PI * 2`.
const PIS_IN_A_TURN: f64 = 2.0;

/// The phase at which the moon is full; before it the moon waxes. Same value as
/// `phase < 0.5`.
const FULL_PHASE: f64 = 0.5;

/// How the moon's face is lit at one phase.
///
/// The lit limb is half the disc. The edge of the shadow (the terminator) is half an
/// ellipse as tall as the disc: drawn round by the limb's own side it cuts the lit half
/// down to a crescent, and drawn round by the other side it adds to it, up to full.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoonFace {
  /// True when the lit limb is the left half of the disc: the moon is waning.
  pub limb_on_the_left: bool,
  /// Half the width of the terminator's ellipse, in pixels of the browser version's
  /// picture of the moon, where the disc's radius is [`MoonFace::RADIUS_PIXELS`].
  pub terminator_half_width: f64,
  /// True when the terminator is drawn round by the right of the disc.
  pub terminator_by_the_right: bool,
}

impl MoonFace {
  /// Width and height of the browser version's picture of the moon, in pixels. Same value
  /// as `size` in moon.js.
  pub const PICTURE_PIXELS: f64 = 128.0;

  /// Radius of the disc in that picture, in pixels. Same value as `half - 2` in moon.js.
  pub const RADIUS_PIXELS: f64 = 62.0;

  /// Colour of the lit part. Same value as the `#e9eef6` in moon.js.
  pub const LIT: [u8; 3] = [0xe9, 0xee, 0xf6];

  /// Colour of the moon's dark seas, which is laid over the lit part at
  /// [`MoonFace::SEA_OPACITY`]. Same value as the `rgba(120, 130, 150, 0.45)` in moon.js.
  pub const SEA: [u8; 3] = [120, 130, 150];

  /// See [`MoonFace::SEA`].
  pub const SEA_OPACITY: f64 = 0.45;

  /// The seas, as x, y and radius in shares of the picture's width, measured from its
  /// top-left corner. Same values as `SEAS` in moon.js.
  pub const SEAS: [[f64; 3]; 4] = [
    [0.38, 0.36, 0.16],
    [0.62, 0.3, 0.1],
    [0.55, 0.62, 0.2],
    [0.3, 0.66, 0.09],
  ];

  /// The face at `phase`: 0 new, 0.5 full, back to new at 1. Mirrors `draw`.
  ///
  /// The width goes through `Math.cos`, so it can differ from JavaScript's in the last
  /// place. Exactly at a half moon that place decides which way round the terminator is
  /// drawn; the ellipse has no width there, so the picture is the same either way.
  #[must_use]
  pub fn at(phase: f64) -> Self {
    let waxing = phase < FULL_PHASE;
    // How far the edge of the shadow bulges across the disc: -1 leaves a thin crescent
    // lit, 0 is a half moon and 1 is full.
    let bulge = -cos(phase * PI * PIS_IN_A_TURN);

    Self {
      limb_on_the_left: !waxing,
      terminator_half_width: bulge.abs() * Self::RADIUS_PIXELS,
      terminator_by_the_right: if waxing { bulge < 0.0 } else { bulge > 0.0 },
    }
  }

  /// Whether the terminator cuts into the lit half (a crescent) instead of adding to it
  /// (a gibbous moon): it does when it is drawn round by the limb's own side.
  #[must_use]
  pub fn is_crescent(&self) -> bool {
    // The limb is on the right unless it is on the left.
    self.terminator_by_the_right != self.limb_on_the_left
  }
}
