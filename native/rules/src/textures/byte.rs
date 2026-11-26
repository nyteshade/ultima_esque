//! A brightness as the byte a canvas stores: the one place a number is cast to a byte for
//! a texel, for the painters here and for the cloud map of `weather::cloud_pattern`.

use world::js_number::round;

/// The brightest a byte holds. Same value as the `255` of every painter in
/// noise-textures.js and as `BYTE_MAX` in cloud-pattern.js.
pub(crate) const BYTE_MAX: f64 = 255.0;

/// A whole number from 0 to 255 as the byte it is. A number outside that range, which no
/// painter gives, stops at the nearest end, and one that is not a number is 0.
pub(crate) fn whole_byte(whole: f64) -> u8 {
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a whole number from 0 to 255 by how every painter makes it; the cast saturates \
              otherwise"
  )]
  let byte = whole as u8;

  byte
}

/// `Math.round(255 * share)` as a byte, for a share from 0 to 1. A share outside that
/// range, which no painter gives, stops at the nearest end.
pub(crate) fn byte_of(share: f64) -> u8 {
  whole_byte(round(BYTE_MAX * share))
}
