//! The shapes of wave the wildlife's tones are.

/// The shape of one tone's wave. Same values as the `OscillatorType` strings
/// `wildlife-calls.js` hands to Web Audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wave {
  /// A pure tone: a whistle.
  Sine,
  /// A tone with a soft buzz to it.
  Triangle,
  /// A harsh, rasping tone.
  Sawtooth,
}

impl Wave {
  /// The name Web Audio knows the wave by, which is how the JavaScript writes it.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Sine => "sine",
      Self::Triangle => "triangle",
      Self::Sawtooth => "sawtooth",
    }
  }
}
