//! Which keys are down, as movement. Mirrors `move`, `running` and `depth` in
//! `renderer/input.js`.

use super::key::Key;

/// The keys that are held, for the avatar's movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeldKeys {
  /// [`Key::Forward`] is down.
  forward: bool,
  /// [`Key::Back`] is down.
  back: bool,
  /// [`Key::Left`] is down.
  left: bool,
  /// [`Key::Right`] is down.
  right: bool,
  /// [`Key::Shift`] is down.
  shift: bool,
  /// [`Key::Dive`] is down.
  dive: bool,
  /// [`Key::Space`] is down.
  space: bool,
}

/// One for a key held one way, minus one for its opposite: `axis` in input.js.
fn axis(positive: bool, negative: bool) -> f64 {
  f64::from(u8::from(positive)) - f64::from(u8::from(negative))
}

impl HeldKeys {
  /// Notes that a key went down or came up. Keys that are only pressed, not held, are
  /// ignored.
  pub fn set(&mut self, key: Key, down: bool) {
    let slot = match key {
      Key::Forward => &mut self.forward,
      Key::Back => &mut self.back,
      Key::Left => &mut self.left,
      Key::Right => &mut self.right,
      Key::Shift => &mut self.shift,
      Key::Dive => &mut self.dive,
      Key::Space => &mut self.space,
      Key::Control
      | Key::ZoomNear
      | Key::ZoomMiddle
      | Key::ZoomFar
      | Key::FirstPerson
      | Key::FreeCamera
      | Key::HideText
      | Key::NextWeather
      | Key::SkipHours
      | Key::Mute => return,
    };

    *slot = down;
  }

  /// Lets go of every key, as when the window loses the keyboard: `held.clear()` on `blur`.
  pub fn release_all(&mut self) {
    *self = Self::default();
  }

  /// Movement intent: right, then forward, each -1, 0 or 1. Opposite keys cancel.
  #[must_use]
  pub fn intent(&self) -> (f64, f64) {
    (axis(self.right, self.left), axis(self.forward, self.back))
  }

  /// True while Shift is held.
  #[must_use]
  pub fn running(&self) -> bool {
    self.shift
  }

  /// Which way a swimmer wants to go: 1 to dive while C is held, -1 to rise while Space is
  /// held, otherwise 0.
  #[must_use]
  pub fn depth(&self) -> f64 {
    axis(self.dive, self.space)
  }
}
