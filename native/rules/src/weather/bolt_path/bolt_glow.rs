//! How the bolt shows for a flash.

use world::js_number::min;

/// The flash, 0–1, is brightened this much for the bolt's opacity. Same value as
/// `BOLT_GAIN` in bolt-path.js.
pub const BOLT_GAIN: f64 = 1.6;

/// At a flash this bright, 0–1, and below, no bolt shows. Same value as
/// `BOLT_SHOWS_FROM`.
pub const BOLT_SHOWS_FROM: f64 = 0.02;

/// How the bolt shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltGlow {
  /// How much of its light the bolt adds to the picture, 0–1.
  pub opacity: f64,
  /// Whether it is drawn at all.
  pub visible: bool,
}

/// How the bolt shows for a flash `flash` bright, 0–1. Under a roof or under ground the
/// flash is seen but not the bolt: whoever draws it passes 0 there.
#[must_use]
pub fn bolt_glow(flash: f64) -> BoltGlow {
  BoltGlow {
    opacity: min(1.0, flash * BOLT_GAIN),
    visible: flash > BOLT_SHOWS_FROM,
  }
}
