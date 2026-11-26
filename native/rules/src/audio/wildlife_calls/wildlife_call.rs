//! One call of an animal, worked out.

/// A draw from 0 to 1 is stretched by this and dropped by [`PAN_DROP`] to place a call
/// between the ears, -1 to 1. Same value as `PAN_SPAN` in wildlife-calls.js.
pub const PAN_SPAN: f64 = 2.0;

/// What a stretched draw is dropped by, so that calls lie evenly to the left and the
/// right. Same value as the `- 1` beside each `PAN_SPAN`.
const PAN_DROP: f64 = 1.0;

/// One tone of a call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tone {
  /// When the tone starts, in seconds after the call does.
  pub start: f64,
  /// Its pitch at the start, in hertz.
  pub frequency: f64,
  /// The pitch a bird's whistle has slid to, exponentially,
  /// [`super::BIRD_SLIDE_SECONDS`] later, in hertz. `None` for the other voices, which
  /// hold their pitch.
  pub slide_to: Option<f64>,
}

/// One call of an animal: `Call` in wildlife-calls.js.
#[derive(Debug, Clone, PartialEq)]
pub struct WildlifeCall {
  /// Where the call is between the ears: -1 left, 1 right.
  pub pan: f64,
  /// How loud each tone gets, 0–1.
  pub level: f64,
  /// Its tones, in the order they start.
  pub tones: Vec<Tone>,
}

/// Where between the ears a call is, -1 to 1, from one `draw` of 0 up to but not 1.
pub(super) fn pan_of(draw: f64) -> f64 {
  draw * PAN_SPAN - PAN_DROP
}
