//! The shapes of filter the soundscape's noise is heard through.

/// Which part of a sound a filter lets through. Same values as the `BiquadFilterType`
/// strings the modules in `renderer/audio/` hand to Web Audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterShape {
  /// What lies below the filter's frequency passes: a rush, a rumble.
  Lowpass,
  /// What lies above the filter's frequency passes: a hiss.
  Highpass,
  /// What lies about the filter's frequency passes, the more narrowly the sharper it is.
  Bandpass,
}

impl FilterShape {
  /// The name Web Audio knows the shape by, which is how the JavaScript writes it.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Lowpass => "lowpass",
      Self::Highpass => "highpass",
      Self::Bandpass => "bandpass",
    }
  }
}
