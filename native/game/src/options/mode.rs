//! Which of the program's jobs to do.

use std::path::PathBuf;

/// The job one run of the program does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
  /// Open a window and walk the world until the player quits.
  Play,
  /// Draw one frame with no window and write it as a PNG at this path.
  Screenshot(PathBuf),
  /// Fly the route in this file and print frame times.
  Bench {
    /// The route file.
    route: PathBuf,
    /// Fly it in the real window, presenting each frame, instead of with no window.
    in_window: bool,
    /// Hand the GPU each part of every frame alone and wait for it, so each part's time is
    /// its own (`--pass-costs`). Only with no window.
    part_by_part: bool,
  },
  /// Run the sound with no device and no picture for `--seconds`, and write it as a
  /// 16-bit WAV file at this path.
  RenderSound(PathBuf),
  /// Print the usage text and stop.
  Help,
}
