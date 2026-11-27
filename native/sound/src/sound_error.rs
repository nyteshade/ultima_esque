//! Every way the sound crate's file work can fail.

use std::fmt;
use std::path::PathBuf;

/// What went wrong writing sound to a file. A missing or refusing audio device is not an
/// error: the game runs silent and says so (`Silence`).
#[derive(Debug)]
pub enum SoundError {
  /// The file could not be written.
  Write {
    /// The file.
    path: PathBuf,
    /// Why.
    source: std::io::Error,
  },
  /// The sound is longer than a WAV file can hold.
  TooLong {
    /// How many frames of two samples were asked to be written.
    frames: usize,
    /// The most a WAV file of 16-bit stereo can hold.
    most: usize,
  },
}

impl fmt::Display for SoundError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Write { path, source } => {
        write!(
          f,
          "could not write the sound file {}: {source}",
          path.display()
        )
      }
      Self::TooLong { frames, most } => write!(
        f,
        "{frames} frames of sound, expected at most {most}, the most a WAV file holds"
      ),
    }
  }
}

impl std::error::Error for SoundError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
      Self::Write { source, .. } => Some(source),
      Self::TooLong { .. } => None,
    }
  }
}
