//! Counts and pixel positions as numbers, each lossy cast in one looked-at place.

/// A pixel count as a number to do arithmetic with.
#[expect(
  clippy::cast_precision_loss,
  reason = "picture sizes are far below 2^53"
)]
pub(crate) fn to_f64(count: usize) -> f64 {
  count as f64
}

/// A pixel coordinate as a position in a row or column: negative values give 0.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "the value is clamped to zero first and saturates above, which callers bound"
)]
pub(crate) fn to_usize(value: f64) -> usize {
  value.max(0.0) as usize
}
