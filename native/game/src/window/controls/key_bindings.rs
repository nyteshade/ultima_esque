//! What a key press does. Mirrors `bindKeys` in `renderer/keys.js`: the zoom presets,
//! taking off and landing, first person, hiding the text on screen, the next weather, two
//! hours on and mute. E, which acts on what is near, is the window's own
//! (`window/app/use_key.rs`).

use rules::{ZOOM_FAR_TILES, ZOOM_MIDDLE_TILES, ZOOM_NEAR_TILES};

use super::key::Key;

/// Longest gap between two Space presses that still counts as a double tap, in
/// milliseconds. Same value as `DOUBLE_TAP_MS` in keys.js.
const DOUBLE_TAP_MILLISECONDS: f64 = 350.0;

/// Something a key press asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
  /// Zoom so the view spans this many tiles.
  Zoom(f64),
  /// Start flying.
  TakeOff,
  /// Return to the ground.
  Land,
  /// Switch between first and third person.
  ToggleFirstPerson,
  /// Switch between the avatar and the free-flying camera.
  ToggleFreeCamera,
  /// Hide the text on screen, or bring it back. Same as `'hide-text'` in keys.js.
  ToggleText,
  /// Turn to the next kind of weather. Same as `'next-weather'` in keys.js.
  NextWeather,
  /// Move the clock on by `rules::keys::SKIP_HOURS`. Same as `'skip-hours'` in keys.js.
  SkipHours,
  /// Mute the sound, or bring it back. Same as `'mute'` in keys.js.
  ToggleMute,
}

/// Turns key presses into commands. Keeps only what a double tap needs: when Space was
/// last pressed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyBindings {
  /// When Space was last pressed, in milliseconds on the caller's clock.
  last_space: f64,
}

impl Default for KeyBindings {
  fn default() -> Self {
    // `let lastSpace = -Infinity`: the first press is never the second of a pair.
    Self {
      last_space: f64::NEG_INFINITY,
    }
  }
}

impl KeyBindings {
  /// What pressing `key` at `now_milliseconds` asks for, if anything. Call it once per
  /// press, not while a key repeats.
  pub fn pressed(&mut self, key: Key, now_milliseconds: f64) -> Option<Command> {
    match key {
      Key::ZoomNear => Some(Command::Zoom(ZOOM_NEAR_TILES)),
      Key::ZoomMiddle => Some(Command::Zoom(ZOOM_MIDDLE_TILES)),
      Key::ZoomFar => Some(Command::Zoom(ZOOM_FAR_TILES)),
      Key::Space => {
        let second = now_milliseconds - self.last_space < DOUBLE_TAP_MILLISECONDS;

        self.last_space = now_milliseconds;

        second.then_some(Command::TakeOff)
      }
      Key::Control => Some(Command::Land),
      Key::FirstPerson => Some(Command::ToggleFirstPerson),
      Key::FreeCamera => Some(Command::ToggleFreeCamera),
      Key::HideText => Some(Command::ToggleText),
      Key::NextWeather => Some(Command::NextWeather),
      Key::SkipHours => Some(Command::SkipHours),
      Key::Mute => Some(Command::ToggleMute),
      Key::Forward | Key::Back | Key::Left | Key::Right | Key::Shift | Key::Dive => None,
    }
  }
}
