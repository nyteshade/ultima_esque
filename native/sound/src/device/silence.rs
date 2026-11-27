//! Why the game is running silent.

use std::fmt;

/// Why there is no sound: a thing the platform may lack, not a fault. The game runs on
/// without sound and says so once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Silence {
  /// The system has no output device.
  NoDevice,
  /// The output device would not say how it plays, with the system's reason.
  NoConfiguration(String),
  /// The device plays its samples in a form this mixer does not write, by name.
  UnwritableFormat(String),
  /// The device has no channels to play into.
  NoChannels,
  /// The device refused the stream, or to start it, with the system's reason.
  Refused(String),
}

impl fmt::Display for Silence {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoDevice => f.write_str("there is no audio output device"),
      Self::NoConfiguration(reason) => {
        write!(f, "the audio device would not say how it plays: {reason}")
      }
      Self::UnwritableFormat(format) => {
        write!(
          f,
          "the audio device plays {format} samples, which the mixer does not write"
        )
      }
      Self::NoChannels => f.write_str("the audio device has no channels"),
      Self::Refused(reason) => write!(f, "the audio device refused to play: {reason}"),
    }
  }
}
