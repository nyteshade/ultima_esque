//! The program: fly over a world in a window, or draw it to a PNG, or bench a route.
//! `game --help` lists the options.

use std::process::ExitCode;

fn main() -> ExitCode {
  match game::run(std::env::args().skip(1)) {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("game: {error}");

      ExitCode::FAILURE
    }
  }
}
