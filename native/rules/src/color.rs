//! Colours as the browser version holds them: three channels of linear light, 0–1 each.
//! Mirrors the parts of `Color` and `ColorManagement` in three.js that the renderer's
//! rules go through.

use world::js_number::{max, min, pow};

/// The largest value of a colour byte, which stands for full intensity. Same value as the
/// `/ 255` in `Color.setHex` in three.js.
const BYTE_MAX: f64 = 255.0;

/// Below this encoded value the sRGB curve is a straight line. Same value as in
/// `SRGBToLinear` in three.js (from IEC 61966-2-1).
const LINEAR_SEGMENT_END: f64 = 0.04045;

/// Slope of the straight part of the sRGB curve: 1 / 12.92 as three.js writes it. Same
/// value as in `SRGBToLinear`.
const LINEAR_SEGMENT_SLOPE: f64 = 0.077_399_380_8;

/// Scale of the curved part of the sRGB curve: 1 / 1.055 as three.js writes it. Same
/// value as in `SRGBToLinear`.
const CURVE_SCALE: f64 = 0.947_867_298_6;

/// Offset of the curved part of the sRGB curve: 0.055 / 1.055 as three.js writes it. Same
/// value as in `SRGBToLinear`.
const CURVE_OFFSET: f64 = 0.052_132_701_4;

/// Exponent of the curved part of the sRGB curve. Same value as in `SRGBToLinear`.
const CURVE_EXPONENT: f64 = 2.4;

/// Three channels of linear light: red, green and blue, each 0–1 for a colour a screen
/// can show.
pub type Rgb = [f64; 3];

/// The sRGB curve's five figures, for a shader that decodes a colour itself: where the
/// straight part ends, its slope, and the scale, offset and exponent of the curved part.
/// The same constants [`encoded_to_linear`] uses.
pub const SRGB_CURVE: [f64; 5] = [
  LINEAR_SEGMENT_END,
  LINEAR_SEGMENT_SLOPE,
  CURVE_SCALE,
  CURVE_OFFSET,
  CURVE_EXPONENT,
];

/// A third, a sixth, a half and two thirds of the way round the colour wheel, where
/// `hue2rgb` in three.js changes from one straight piece to the next.
const THIRD: f64 = 1.0 / 3.0;
/// See [`THIRD`].
const SIXTH: f64 = 1.0 / 6.0;
/// See [`THIRD`].
const HALF: f64 = 1.0 / 2.0;
/// See [`THIRD`].
const TWO_THIRDS: f64 = 2.0 / 3.0;

/// Slope of the rising and falling pieces of `hue2rgb`: each crosses its range in a sixth
/// of the wheel. Same value as the `6` in `hue2rgb`.
const HUE_SLOPE: f64 = 6.0;

/// Linear light, 0–1, of one sRGB-encoded colour byte. Mirrors `SRGBToLinear`.
fn channel_to_linear(byte: u8) -> f64 {
  encoded_to_linear(f64::from(byte) / BYTE_MAX)
}

/// Linear light of one sRGB-encoded channel given as 0–1. Mirrors `SRGBToLinear` in
/// three.js. Public so that a shader which must decode a colour itself is written from
/// the same figures: see [`SRGB_CURVE`].
#[must_use]
pub fn encoded_to_linear(encoded: f64) -> f64 {
  if encoded < LINEAR_SEGMENT_END {
    encoded * LINEAR_SEGMENT_SLOPE
  } else {
    pow(encoded * CURVE_SCALE + CURVE_OFFSET, CURVE_EXPONENT)
  }
}

/// Linear red, green and blue of a colour written as three sRGB bytes (the `#rrggbb` of
/// the world manifest and of the browser version's palettes). Mirrors
/// `new THREE.Color('#rrggbb')`. The curved part goes through `Math.pow`, so an answer
/// can differ from JavaScript's in the last place.
#[must_use]
pub fn srgb_to_linear(rgb: [u8; 3]) -> Rgb {
  rgb.map(channel_to_linear)
}

/// Moves `color` toward `target` by `share`: 0 leaves it, 1 arrives. Mirrors
/// `Color.lerp` in three.js, with its order of operations.
#[must_use]
pub fn lerp(color: Rgb, target: Rgb, share: f64) -> Rgb {
  let [r, g, b] = color;
  let [tr, tg, tb] = target;

  [
    r + (tr - r) * share,
    g + (tg - g) * share,
    b + (tb - b) * share,
  ]
}

/// Brightens or darkens `color` by `factor`. Mirrors `Color.multiplyScalar` in three.js.
#[must_use]
pub fn scale(color: Rgb, factor: f64) -> Rgb {
  color.map(|channel| channel * factor)
}

/// One channel of a hue. Mirrors `hue2rgb` in three.js: `low` and `high` are the darkest
/// and brightest a channel gets, `turn` how far round the wheel the channel is read.
fn hue_to_channel(low: f64, high: f64, turn: f64) -> f64 {
  let mut turn = turn;

  if turn < 0.0 {
    turn += 1.0;
  }

  if turn > 1.0 {
    turn -= 1.0;
  }

  if turn < SIXTH {
    return low + (high - low) * HUE_SLOPE * turn;
  }

  if turn < HALF {
    return high;
  }

  if turn < TWO_THIRDS {
    return low + (high - low) * HUE_SLOPE * (TWO_THIRDS - turn);
  }

  low
}

/// Linear red, green and blue of a colour given as hue (in turns of the colour wheel, any
/// number), saturation and lightness (0–1 each, brought into range if outside), as CSS
/// `hsl()` means them. Mirrors `Color.setHSL(h, s, l, SRGBColorSpace)` in three.js. The
/// curved part of the sRGB curve goes through `Math.pow`, so an answer can differ from
/// JavaScript's in the last place.
#[must_use]
pub fn hsl_to_linear(hue: f64, saturation: f64, lightness: f64) -> Rgb {
  // `euclideanModulo(h, 1)` and the two `clamp`s.
  let hue = ((hue % 1.0) + 1.0) % 1.0;
  let saturation = max(0.0, min(1.0, saturation));
  let lightness = max(0.0, min(1.0, lightness));

  if saturation == 0.0 {
    return [lightness; 3].map(encoded_to_linear);
  }

  let high = if lightness <= HALF {
    lightness * (1.0 + saturation)
  } else {
    lightness + saturation - (lightness * saturation)
  };
  let low = (2.0 * lightness) - high;

  [
    hue_to_channel(low, high, hue + THIRD),
    hue_to_channel(low, high, hue),
    hue_to_channel(low, high, hue - THIRD),
  ]
  .map(encoded_to_linear)
}

/// The colour as `#rrggbb` text, for comparing a palette entry with the JavaScript's.
#[must_use]
pub fn hex_text([red, green, blue]: [u8; 3]) -> String {
  format!("#{red:02x}{green:02x}{blue:02x}")
}
