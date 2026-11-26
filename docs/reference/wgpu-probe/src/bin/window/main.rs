//! Open a winit window and draw a triangle to it every frame.
//!
//! Usage: `window [--seconds N] [--no-vsync] [--borderless | --exclusive] [--grab]`
//!
//! - `--seconds N`  exit by itself after N seconds (otherwise: close the window or press Escape)
//! - `--no-vsync`   present without waiting for the display
//! - `--borderless` borderless fullscreen on the current monitor
//! - `--exclusive`  exclusive fullscreen in the monitor's largest, fastest mode
//! - `--grab`       lock and hide the cursor; raw mouse motion is counted either way
//!
//! One file per thing: `app.rs` (`App`), `options.rs` (`Options`), `fullscreen_mode.rs`
//! (`FullscreenMode`), `grab_cursor.rs` (`grab_cursor`).

mod app;
mod fullscreen_mode;
mod grab_cursor;
mod options;

use std::process::ExitCode;

use winit::event_loop::{ControlFlow, EventLoop};

use wgpu_probe::ProbeError;

use app::App;
use options::Options;

/// Read the arguments and run the event loop until the window closes.
fn run() -> Result<(), ProbeError> {
  let options = Options::from_arguments(std::env::args().skip(1))?;

  // On macOS the event loop must be created on the main thread; winit panics otherwise.
  let event_loop = EventLoop::new().map_err(ProbeError::EventLoop)?;
  // Run the loop continuously instead of sleeping until the next OS event.
  event_loop.set_control_flow(ControlFlow::Poll);

  let mut app = App::new(options);
  event_loop
    .run_app(&mut app)
    .map_err(ProbeError::EventLoop)?;

  // winit's callbacks return nothing, so a failure inside one is carried out through `app`.
  app.into_result()
}

fn main() -> ExitCode {
  match run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("window: {error}");

      ExitCode::FAILURE
    }
  }
}
