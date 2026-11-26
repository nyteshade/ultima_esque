//! A share of full brightness as the byte a canvas stores.

use world::js_number::{min, round};

/// The brightest a byte holds. Same value as the `255` of every painter in
/// noise-textures.js.
const FULL: f64 = 255.0;

/// `Math.round(255 * Math.min(1, share))` as the byte a canvas keeps of it: a gray no
/// brighter than white. A canvas stops a number below 0 at 0, as the cast here does.
/// `byte_of` in `rules::textures` is the same rule, and is not public.
pub(super) fn gray_byte(share: f64) -> u8 {
  let rounded = round(FULL * min(1.0, share));

  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a whole number no greater than 255; the cast stops one below 0 at 0, as a canvas does"
  )]
  let byte = rounded as u8;

  byte
}
