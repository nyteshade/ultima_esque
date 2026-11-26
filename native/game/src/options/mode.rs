//! Which of the program's jobs to do.

use std::path::PathBuf;

/// The job one run of the program does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
  /// Open a window and fly freely until Escape.
  Play,
  /// Draw one frame with no window and write it as a PNG at this path.
  Screenshot(PathBuf),
  /// Fly the route in this file and print frame times.
  Bench {
    /// The route file.
    route: PathBuf,
    /// Fly it in the real window, presenting each frame, instead of with no window.
    in_window: bool,
  },
  /// Print the usage text and stop.
  Help,
}
