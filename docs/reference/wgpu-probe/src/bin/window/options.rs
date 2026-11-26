//! What the command line asked for.

use std::time::Duration;

use wgpu_probe::ProbeError;

use crate::fullscreen_mode::FullscreenMode;

/// The command-line choices for one run of the window probe.
pub(crate) struct Options {
  /// Exit by itself after this long. `None` runs until the window is closed.
  pub(crate) run_for: Option<Duration>,
  /// Wait for the display before presenting each frame.
  pub(crate) vsync: bool,
  /// Whether and how the window fills the screen.
  pub(crate) fullscreen: FullscreenMode,
  /// Lock and hide the cursor.
  pub(crate) grab_cursor: bool,
}

impl Options {
  /// Read the choices from the arguments after the program name.
  ///
  /// # Errors
  /// [`ProbeError::Argument`] naming the argument that was not understood.
  pub(crate) fn from_arguments(
    mut arguments: impl Iterator<Item = String>,
  ) -> Result<Self, ProbeError> {
    let mut options = Self {
      run_for: None,
      vsync: true,
      fullscreen: FullscreenMode::Windowed,
      grab_cursor: false,
    };

    while let Some(argument) = arguments.next() {
      match argument.as_str() {
        "--seconds" => {
          let value = arguments.next().ok_or_else(|| {
            ProbeError::Argument("--seconds is followed by nothing, expected a number".to_owned())
          })?;
          // `try_from_secs_f32` refuses negative, infinite and NaN values, where
          // `from_secs_f32` panics.
          let run_for = value
            .parse()
            .ok()
            .and_then(|seconds| Duration::try_from_secs_f32(seconds).ok());
          options.run_for = Some(run_for.ok_or_else(|| {
            ProbeError::Argument(format!(
              "--seconds {value}, expected a number of seconds, 0 or more"
            ))
          })?);
        }
        "--no-vsync" => options.vsync = false,
        "--borderless" => options.fullscreen = FullscreenMode::Borderless,
        "--exclusive" => options.fullscreen = FullscreenMode::Exclusive,
        "--grab" => options.grab_cursor = true,
        other => {
          return Err(ProbeError::Argument(format!(
            "{other}, expected --seconds N, --no-vsync, --borderless, --exclusive or --grab"
          )));
        }
      }
    }

    Ok(options)
  }
}
