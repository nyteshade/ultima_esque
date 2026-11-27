//! Colours blurred together: what a coarser level paints a part with when it stands for
//! parts of several colours.

use rules::color::{Rgb, srgb_to_linear};

/// The colour `share` of the way from one sRGB colour to another, in linear light, where
/// light adds as it does to the eye from far off.
pub(super) fn mixed(from: [u8; 3], to: [u8; 3], share: f64) -> Rgb {
  let (from, to) = (srgb_to_linear(from), srgb_to_linear(to));

  [0, 1, 2].map(|channel| from[channel] + (to[channel] - from[channel]) * share)
}

/// The mean of several sRGB colours, in linear light; black for none.
pub(super) fn mean(colors: &[[u8; 3]]) -> Rgb {
  let count = crate::number::real(colors.len().max(1));

  colors
    .iter()
    .map(|color| srgb_to_linear(*color))
    .fold([0.0; 3], |sum, color| {
      [0, 1, 2].map(|channel| sum[channel] + color[channel] / count)
    })
}
