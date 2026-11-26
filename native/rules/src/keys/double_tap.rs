//! Telling a double tap from a single one.

/// Longest gap between two taps that still counts as a double tap, in milliseconds.
/// Same value as `DOUBLE_TAP_MS` in key-bindings.js.
pub const DOUBLE_TAP_MS: f64 = 350.0;

/// Tells a double tap from a single one. Mirrors `createDoubleTap`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoubleTap {
  /// When the last tap came, in milliseconds; endlessly long ago before the first.
  last: f64,
}

impl Default for DoubleTap {
  fn default() -> Self {
    Self::new()
  }
}

impl DoubleTap {
  /// A watcher that has seen no tap yet.
  pub fn new() -> Self {
    Self {
      last: f64::NEG_INFINITY,
    }
  }

  /// Takes a tap at a time, in milliseconds, and says whether it comes less than
  /// [`DOUBLE_TAP_MS`] after the one before.
  pub fn tap(&mut self, now: f64) -> bool {
    let double = now - self.last < DOUBLE_TAP_MS;

    self.last = now;

    double
  }
}
