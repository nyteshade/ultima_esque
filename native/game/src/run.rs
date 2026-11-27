//! Do the job the command line asked for.

use crate::bench::offscreen_bench;
use crate::game_error::GameError;
use crate::land::list_landmarks;
use crate::options::{Mode, Options, USAGE};
use crate::screenshot::screenshot;
use crate::sound::render_sound;
use crate::window::run_window;

/// Runs the program with the given arguments (those after the program's name) to its end.
///
/// On macOS this must be called on the main thread, since it may open a window.
///
/// # Errors
///
/// Any [`GameError`]: an argument was not understood, or the job failed.
pub fn run(arguments: impl Iterator<Item = String>) -> Result<(), GameError> {
  let options = Options::from_arguments(arguments)?;

  // `--landmark list` prints the landmarks and does nothing else, whatever job the rest of
  // the line names: it must not open a window on the way.
  if !matches!(options.mode, Mode::Help) && list_landmarks(&options)? {
    return Ok(());
  }

  match &options.mode {
    Mode::Help => {
      print!("{USAGE}");

      Ok(())
    }
    Mode::Screenshot(output) => screenshot(&options, output),
    Mode::Bench {
      route,
      in_window: false,
      part_by_part,
    } => offscreen_bench(&options, route, *part_by_part),
    Mode::Bench {
      route,
      in_window: true,
      ..
    } => run_window(&options, Some(route)),
    Mode::Play => run_window(&options, None),
    Mode::RenderSound(output) => render_sound(&options, output),
  }
}
