//! The choices about the sound.

use std::path::PathBuf;

use models::BuildingKind;

use super::options::{number_in, value_of};
use crate::game_error::GameError;

/// The choices about the sound.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundOptions {
  /// Whether to play sound: `Some(true)` for `--sound`, `Some(false)` for `--no-sound`,
  /// `None` for the mode's own (on in the window, off for a bench).
  pub play: Option<bool>,
  /// How loud the whole mix is, 0–1, as a share of the rules' `MASTER_LEVEL`.
  pub volume: f64,
  /// For `--render-sound`: where to write the WAV file.
  pub render_to: Option<PathBuf>,
  /// For `--render-sound`: start in a room of the nearest building of this kind.
  pub inside: Option<BuildingKind>,
}

impl Default for SoundOptions {
  fn default() -> Self {
    Self {
      play: None,
      volume: 1.0,
      render_to: None,
      inside: None,
    }
  }
}

impl SoundOptions {
  /// Whether a window run plays sound: as asked, or else in the window and not for a bench,
  /// whose runs are to be measured, not heard. `bench` says whether the run is a bench's.
  #[must_use]
  pub fn plays(&self, bench: bool) -> bool {
    self.play.unwrap_or(!bench)
  }

  /// Takes `flag` and its value if it is one of the sound's. Gives whether it was.
  ///
  /// # Errors
  ///
  /// [`GameError::Argument`] when the flag's value is not understood.
  pub(super) fn take(
    &mut self,
    flag: &str,
    rest: &mut impl Iterator<Item = String>,
  ) -> Result<bool, GameError> {
    match flag {
      "--sound" => self.play = Some(true),
      "--no-sound" => self.play = Some(false),
      "--volume" => {
        self.volume = number_in("--volume", "a share of full volume, 0 to 1", 0.0, 1.0, rest)?;
      }
      "--render-sound" => {
        self.render_to = Some(PathBuf::from(value_of(
          "--render-sound",
          "a WAV path",
          rest,
        )?));
      }
      "--inside" => {
        let names: Vec<&str> = BuildingKind::ALL.iter().map(|kind| kind.name()).collect();
        let expected = format!("a kind of building: {}", names.join(", "));
        let value = value_of("--inside", &expected, rest)?;

        self.inside = Some(
          BuildingKind::ALL
            .into_iter()
            .find(|kind| kind.name() == value)
            .ok_or_else(|| GameError::Argument(format!("--inside {value}, expected {expected}")))?,
        );
      }
      _ => return Ok(false),
    }

    Ok(true)
  }
}
