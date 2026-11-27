//! Every way the program can fail.

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::path::PathBuf;

use render::RenderError;
use rules::RulesError;
use sound::SoundError;
use world::WorldError;

/// Why the program stopped. Each message names what was found and what was expected.
#[derive(Debug)]
pub enum GameError {
  /// A command-line argument was not understood. The text says which and what was expected.
  Argument(String),
  /// The world could not be read.
  World(WorldError),
  /// Drawing failed.
  Render(RenderError),
  /// A rule could not answer about the world, such as where the avatar may stand.
  Rules(RulesError),
  /// A route file could not be read from disk.
  ReadRoute {
    /// The file that was asked for.
    path: PathBuf,
    /// What the operating system said.
    source: std::io::Error,
  },
  /// A route file is not a route. The text says what is wrong with it.
  Route {
    /// The route file.
    path: PathBuf,
    /// What was found and what was expected.
    message: String,
  },
  /// The frame log of a bench could not be created or written.
  WriteFrameLog {
    /// The log file.
    path: PathBuf,
    /// What the operating system said.
    source: std::io::Error,
  },
  /// The event loop could not be created or stopped with an error.
  EventLoop(winit::error::EventLoopError),
  /// The operating system refused to create a window.
  CreateWindow(winit::error::OsError),
  /// A sound file could not be written.
  Sound(SoundError),
}

impl Display for GameError {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    match self {
      Self::Argument(message) => write!(f, "bad argument: {message} (--help lists them all)"),
      Self::World(source) => write!(f, "{source}"),
      Self::Render(source) => write!(f, "{source}"),
      Self::Rules(source) => write!(f, "{source}"),
      Self::ReadRoute { path, source } => write!(f, "cannot read {}: {source}", path.display()),
      Self::Route { path, message } => write!(f, "{} is not a route: {message}", path.display()),
      Self::WriteFrameLog { path, source } => {
        write!(f, "cannot write the frame log {}: {source}", path.display())
      }
      Self::EventLoop(source) => write!(f, "the event loop failed: {source}"),
      Self::CreateWindow(source) => write!(f, "the window could not be created: {source}"),
      Self::Sound(source) => write!(f, "{source}"),
    }
  }
}

impl Error for GameError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      Self::World(source) => Some(source),
      Self::Render(source) => Some(source),
      Self::Rules(source) => Some(source),
      Self::ReadRoute { source, .. } | Self::WriteFrameLog { source, .. } => Some(source),
      Self::EventLoop(source) => Some(source),
      Self::CreateWindow(source) => Some(source),
      Self::Sound(source) => Some(source),
      Self::Argument(_) | Self::Route { .. } => None,
    }
  }
}

impl From<WorldError> for GameError {
  fn from(source: WorldError) -> Self {
    Self::World(source)
  }
}

impl From<RulesError> for GameError {
  fn from(source: RulesError) -> Self {
    Self::Rules(source)
  }
}

impl From<RenderError> for GameError {
  fn from(source: RenderError) -> Self {
    Self::Render(source)
  }
}

impl From<SoundError> for GameError {
  fn from(source: SoundError) -> Self {
    Self::Sound(source)
  }
}
