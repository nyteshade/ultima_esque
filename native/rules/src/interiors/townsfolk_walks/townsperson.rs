//! One of the townsfolk.

use crate::interiors::furnishing::Palette;

/// One of the townsfolk of an open-air place, as they are now. Mirrors the
/// `Townsperson` typedef in `renderer/interiors/townsfolk-walks.js`.
#[derive(Debug, Clone, PartialEq)]
pub struct Townsperson {
  /// What they look like and wear. Every part is given except where they go bareheaded.
  pub look: Palette,
  /// True for one who keeps late hours and carries a lantern.
  pub lantern: bool,
  /// Where they are, as `(x, z)` in meters.
  pub at: (f64, f64),
  /// Where they are walking to, as `(x, z)` in meters.
  pub goal: (f64, f64),
  /// How long they still stand where they are, in seconds.
  pub wait: f64,
  /// How fast they walk, in meters per second.
  pub pace: f64,
  /// How long they have been going round something, in seconds.
  pub stuck: f64,
  /// Which way they face, in radians about the vertical axis.
  pub turn: f64,
  /// True while they are out in the streets.
  pub out: bool,
  /// True while their lantern is lit.
  pub lit: bool,
  /// How fast they moved this frame, in meters per second.
  pub speed: f64,
}
