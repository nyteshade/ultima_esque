//! What each key does.

/// Something a key can ask for. Mirrors the values of `BINDINGS` in
/// `renderer/key-bindings.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
  /// Zoom to the near view.
  ZoomNear,
  /// Zoom to the middle view.
  ZoomMiddle,
  /// Zoom to the far view.
  ZoomFar,
  /// One tap of the key that, tapped twice close together, takes off.
  Tap,
  /// Land.
  Land,
  /// Turn to the next weather.
  NextWeather,
  /// Move the clock on by [`crate::keys::SKIP_HOURS`].
  SkipHours,
  /// Mute or unmute the sound.
  Mute,
  /// Hide or show the text on screen.
  HideText,
  /// Switch between first and third person.
  FirstPerson,
  /// Go through the door or entrance at hand, or speak to whoever is near.
  Use,
}

impl KeyAction {
  /// The action's name as key-bindings.js spells it.
  pub fn id(self) -> &'static str {
    match self {
      Self::ZoomNear => "zoom-near",
      Self::ZoomMiddle => "zoom-middle",
      Self::ZoomFar => "zoom-far",
      Self::Tap => "tap",
      Self::Land => "land",
      Self::NextWeather => "next-weather",
      Self::SkipHours => "skip-hours",
      Self::Mute => "mute",
      Self::HideText => "hide-text",
      Self::FirstPerson => "first-person",
      Self::Use => "use",
    }
  }
}

/// What a key does, or `None` for a key that does nothing. `code` is the key's code as
/// the browser names it (`KeyE`, `Digit1`), which is also how winit's `KeyCode` is
/// spelled. Same table as `BINDINGS` in key-bindings.js:
///
/// - 1, 2, 3: near, middle and far zoom.
/// - Space twice: fly. Either Ctrl: land.
/// - E: go through the door or entrance at hand, or speak to whoever is near.
/// - F: first or third person. T: next weather. G: two hours on. M: mute. H: hide or
///   show the text on screen.
pub fn action_for(code: &str) -> Option<KeyAction> {
  match code {
    "Digit1" => Some(KeyAction::ZoomNear),
    "Digit2" => Some(KeyAction::ZoomMiddle),
    "Digit3" => Some(KeyAction::ZoomFar),
    "Space" => Some(KeyAction::Tap),
    "ControlLeft" | "ControlRight" => Some(KeyAction::Land),
    "KeyT" => Some(KeyAction::NextWeather),
    "KeyG" => Some(KeyAction::SkipHours),
    "KeyM" => Some(KeyAction::Mute),
    "KeyH" => Some(KeyAction::HideText),
    "KeyF" => Some(KeyAction::FirstPerson),
    "KeyE" => Some(KeyAction::Use),
    _ => None,
  }
}
