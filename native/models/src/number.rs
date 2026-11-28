//! The few number conversions the model builders need, each written once.
//!
//! Geometry is worked out in `f64` and stored as `f32`, and counts turn into lengths and
//! back. Every such cast can lose something, so each lives here with its reason and no
//! builder writes `as`.

/// A length or a colour channel as the mesh stores it. A model is at most a few hundred
/// metres across, so the nearest `f32` is within a hundredth of a millimetre.
#[expect(
  clippy::cast_possible_truncation,
  reason = "a vertex is stored as f32; model coordinates are far inside its range"
)]
pub(crate) fn narrow(value: f64) -> f32 {
  value as f32
}

/// A count as a number to do arithmetic with. Counts here are segments and items, far
/// below 2^53, so nothing is lost.
#[expect(
  clippy::cast_precision_loss,
  reason = "counts of segments and items are far below 2^53"
)]
pub(crate) fn real(count: usize) -> f64 {
  count as f64
}

/// A share of 255 as a byte, for a corner's weight on its second bone: `share` is 0–1, and
/// anything outside that is taken to the nearer end.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "the share is clamped to 0-1 and scaled to 0-255 before the cast"
)]
pub(crate) fn share_byte(share: f64) -> u8 {
  (share.clamp(0.0, 1.0) * f64::from(u8::MAX)).round() as u8
}

/// The whole number of things that fit in `value`, rounded down; none for a negative or
/// NaN value.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "the value is floored and clamped to zero first; `as` saturates above"
)]
pub(crate) fn whole(value: f64) -> usize {
  if value.is_nan() {
    return 0;
  }

  value.floor().max(0.0) as usize
}

/// The nearest whole number of things to `value`; none for a negative or NaN value.
pub(crate) fn nearest(value: f64) -> usize {
  whole(value + HALF)
}

/// Added before rounding down to round to the nearest.
const HALF: f64 = 0.5;

/// A position in a vertex list as an index buffer stores it. A mesh never reaches 2^32
/// vertices; one that did would get the last index, and the mesh check would report it.
pub(crate) fn index(position: usize) -> u32 {
  u32::try_from(position).unwrap_or(u32::MAX)
}

/// A stored index as a position in a list.
pub(crate) fn place(index: u32) -> usize {
  usize::try_from(index).unwrap_or(usize::MAX)
}

/// A seed or a small signed step as the integer hash takes it, wrapping as JavaScript's
/// `| 0` does.
pub(crate) fn hashable(value: u32) -> i32 {
  value.cast_signed()
}

/// A value as the nearest whole number, negative or not: the cell of a grid a
/// coordinate falls in. NaN gives zero.
#[expect(
  clippy::cast_possible_truncation,
  reason = "the value is rounded first; `as` saturates far beyond any coordinate"
)]
pub(crate) fn whole_signed(value: f64) -> i64 {
  if value.is_nan() {
    return 0;
  }

  value.round() as i64
}
