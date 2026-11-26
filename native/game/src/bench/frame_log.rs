//! `--frame-log`: one line per frame of a bench, for finding which frames ran long.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use super::frame_line::FrameLine;
use crate::game_error::GameError;

/// A text file that takes one [`FrameLine`] per frame: a header line that names the columns,
/// then the frames, columns separated by tabs.
#[derive(Debug)]
pub struct FrameLog {
  /// Where the file is, for an error to name.
  path: PathBuf,
  /// The file, buffered so that a line costs no system call while a frame is being timed.
  file: BufWriter<File>,
}

impl FrameLog {
  /// Creates (or empties) the file at `path` and writes the header naming `passes`, the GPU
  /// passes each frame's line will carry a time for, in order.
  ///
  /// # Errors
  ///
  /// [`GameError::WriteFrameLog`] if the file cannot be created or written.
  pub fn create(path: &Path, passes: &[&str]) -> Result<Self, GameError> {
    let mut log = Self {
      path: path.to_path_buf(),
      file: BufWriter::new(
        File::create(path).map_err(|source| GameError::WriteFrameLog {
          path: path.to_path_buf(),
          source,
        })?,
      ),
    };

    log.write(&FrameLine::header(passes))?;

    Ok(log)
  }

  /// Adds one frame's line.
  ///
  /// # Errors
  ///
  /// [`GameError::WriteFrameLog`] if the file cannot be written.
  pub fn frame(&mut self, line: &FrameLine) -> Result<(), GameError> {
    self.write(&line.text())
  }

  /// Writes what is still buffered. Call once after the last frame: a buffer dropped unflushed
  /// would lose its error.
  ///
  /// # Errors
  ///
  /// [`GameError::WriteFrameLog`] if the file cannot be written.
  pub fn finish(mut self) -> Result<(), GameError> {
    self
      .file
      .flush()
      .map_err(|source| GameError::WriteFrameLog {
        path: self.path,
        source,
      })
  }

  /// Writes one line of text and its line end.
  fn write(&mut self, line: &str) -> Result<(), GameError> {
    writeln!(self.file, "{line}").map_err(|source| GameError::WriteFrameLog {
      path: self.path.clone(),
      source,
    })
  }
}
