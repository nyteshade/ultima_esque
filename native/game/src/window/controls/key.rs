//! The keys that mean something.

/// A key the program answers to, named for what it is on the keyboard. The same keys as
/// `renderer/input.js` and `renderer/keys.js` read, and V, which the browser version has no
/// use for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
  /// W or the up arrow: forward.
  Forward,
  /// S or the down arrow: back.
  Back,
  /// A or the left arrow: left.
  Left,
  /// D or the right arrow: right.
  Right,
  /// Either Shift: run, or boost in flight.
  Shift,
  /// C: dive while swimming.
  Dive,
  /// Space: rise while swimming; twice in quick succession, take off.
  Space,
  /// Either Ctrl: land.
  Control,
  /// 1: the near zoom.
  ZoomNear,
  /// 2: the middle zoom.
  ZoomMiddle,
  /// 3: the far zoom.
  ZoomFar,
  /// F: first or third person.
  FirstPerson,
  /// V: the free-flying camera of phase 1, or back to the avatar. Native only.
  FreeCamera,
  /// H: hide the text on screen, or bring it back.
  HideText,
  /// T: the next kind of weather.
  NextWeather,
  /// G: two hours on.
  SkipHours,
  /// M: mute the sound, or bring it back.
  Mute,
}
