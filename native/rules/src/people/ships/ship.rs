//! One ship as it sails and shows.

/// One ship: where it is, how it sails and how it shows. `Ship` in ship-courses.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ship {
  /// Its number, counted from 0 as ships appear, never used twice.
  pub id: u64,
  /// Where it is, in tiles east.
  pub x: f64,
  /// Where it is, in tiles south.
  pub y: f64,
  /// Which way it sails, in radians: 0 is south.
  pub heading: f64,
  /// Which way it puts its helm over at a shoal: 1 or -1.
  pub helm: f64,
  /// How much of the next ring of wake is still to sail, 0–1.
  pub trail: f64,
  /// Where it shows, in meters east: the copy of it nearest the avatar.
  pub px: f64,
  /// How high its waterline shows, in meters: in the sea's surface.
  pub py: f64,
  /// Where it shows, in meters south.
  pub pz: f64,
  /// How far its bow is raised by the swell, in radians.
  pub pitch: f64,
  /// How far it heels, in radians.
  pub roll: f64,
}

impl Ship {
  /// The ship's own number as JavaScript holds it: the same count, as a number that can be
  /// multiplied by a share of a turn.
  #[must_use]
  pub fn number(&self) -> f64 {
    #[expect(
      clippy::cast_precision_loss,
      reason = "counted up from 0 one at a time, so far below 2^53, where every whole number is exact"
    )]
    let number = self.id as f64;

    number
  }
}
