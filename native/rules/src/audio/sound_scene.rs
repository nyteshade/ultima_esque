//! What there is to hear where the listener stands.

use super::underfoot::Underfoot;

/// What there is to hear at a moment: what the listener works out from the place, the
/// hour and the weather, and what the soundscape plays from. `Scene` in
/// `renderer/audio/soundscape.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundScene {
  /// How fast the avatar is moving, in meters per second.
  pub speed: f64,
  /// True while the avatar is walking, not flying.
  pub on_foot: bool,
  /// What is underfoot.
  pub surface: Underfoot,
  /// How hard it is raining, 0–1.
  pub rain: f64,
  /// How windy it is where the listener is, 0–1.
  pub wind: f64,
  /// How close the sea is, 0–1.
  pub surf: f64,
  /// True while the listener is under the sea.
  pub underwater: bool,
  /// True under a roof or underground.
  pub sheltered: bool,
  /// How much daylight there is, 0–1.
  pub day: f64,
  /// How much birdsong and insect noise the place has, 0–1.
  pub life: f64,
  /// How much fire is burning nearby, 0–1.
  pub fire: f64,
  /// True in marshy country, where frogs call after dark. False where the JavaScript
  /// leaves it out.
  pub frogs: bool,
  /// How much of the dawn chorus is on, 0–1. 0 where the JavaScript leaves it out.
  pub chorus: f64,
}
