//! Reading an array element by a number, as `array[index]` does.

/// What `array[index]` gives for a typed array and a number: the element when `index` is
/// a whole number inside the array, and `None` where JavaScript gives `undefined` (NaN,
/// an infinity, a fraction, a negative or a position past the end).
pub fn element<T: Copy>(array: &[T], index: f64) -> Option<T> {
  // Negative zero passes on purpose: JavaScript reads `array[-0]` as `array[0]`.
  if index.is_nan() || index < 0.0 || index.trunc() != index {
    return None;
  }

  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "index is a whole number of zero or more; one too large for usize saturates \
              to usize::MAX, which is past the end of any slice and so reads as None"
  )]
  let position = index as usize;

  array.get(position).copied()
}
