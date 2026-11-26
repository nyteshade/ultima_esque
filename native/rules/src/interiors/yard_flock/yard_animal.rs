//! One animal of a village.

/// One animal of a village, as it is now. Mirrors the `YardAnimal` typedef in
/// `renderer/interiors/yard-flock.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YardAnimal {
  /// True for a hen, false for a sheep.
  pub hen: bool,
  /// Where it is along x, in meters.
  pub x: f64,
  /// Where it is along z, in meters.
  pub z: f64,
  /// How high it is drawn, in meters: below 0 for a sheep lying down.
  pub y: f64,
  /// Which way it faces, in radians about the vertical axis.
  pub turn: f64,
  /// How long it still stands where it is, in seconds.
  pub rest: f64,
  /// How fast it walks, in meters per second.
  pub pace: f64,
  /// How far through its step it is, in radians.
  pub stride: f64,
  /// How far a sheep has lain down, 0–1.
  pub down: f64,
  /// False for a hen shut in for the night.
  pub shown: bool,
  /// True in a frame it walks.
  pub walking: bool,
  /// How far a hen's body tips forward as it pecks, in radians.
  pub nod: f64,
  /// How far each of a sheep's four legs swings, in radians: the front pair first.
  /// Nothing for a hen.
  pub legs: Option<[f64; 4]>,
  /// How far a sheep's neck is lowered, in radians.
  pub neck: f64,
}
