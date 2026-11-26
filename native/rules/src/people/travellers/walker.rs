//! One traveller, with the mule they lead and the fire they camp by.

use crate::figure_look::FigureLook;

/// A pack mule on its lead: `Mule` in road-walkers.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mule {
  /// Where it is, in tiles east.
  pub x: f64,
  /// Where it is, in tiles south.
  pub y: f64,
  /// How far through its stride it is, in radians.
  pub stride: f64,
  /// Which way it faces, in radians.
  pub turn: f64,
  /// Where it shows, in meters east.
  pub px: f64,
  /// The height of the ground under it, in meters.
  pub py: f64,
  /// Where it shows, in meters south.
  pub pz: f64,
  /// How far its legs swing each way, in radians: each leg is turned by
  /// `crate::wildlife::leg_swing` of the stride, the leg and this.
  pub swing: f64,
}

/// A camper's fire: `Fire` in road-walkers.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fire {
  /// True while the fire burns: from nightfall till morning.
  pub burning: bool,
  /// Where it burns, in meters east.
  pub x: f64,
  /// The height of the ground under it, in meters.
  pub y: f64,
  /// Where it burns, in meters south.
  pub z: f64,
  /// How bright its light is, in three.js's units for a point light.
  pub light: f64,
  /// The flame's size, as shares of the model's width, height and depth.
  pub flame: [f64; 3],
}

/// One traveller: `Walker` in road-walkers.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walker {
  /// The traveller's number, counted from 0, never used twice.
  pub id: u64,
  /// What they look like.
  pub look: FigureLook,
  /// The pack mule they lead, if any.
  pub mule: Option<Mule>,
  /// Their campfire, once they have camped.
  pub fire: Option<Fire>,
  /// Where they are, in tiles east.
  pub x: f64,
  /// Where they are, in tiles south.
  pub y: f64,
  /// The tile they last left, as its column and row.
  pub from: [f64; 2],
  /// The tile they make for.
  pub to: [f64; 2],
  /// How fast they walk, in meters per second.
  pub pace: f64,
  /// Which way they face, in radians.
  pub turn: f64,
  /// Where they show, in meters east: the copy nearest the avatar.
  pub px: f64,
  /// The height of the ground under them, in meters. A sleeper is drawn `ASLEEP_LIFT`
  /// above it, and one sitting where the figure's own `seated_at` puts them.
  pub py: f64,
  /// Where they show, in meters south.
  pub pz: f64,
  /// How fast their legs go, in meters per second: 0 standing.
  pub speed: f64,
  /// True while they are camped by their fire, sitting on the ground with knees drawn up
  /// unless asleep.
  pub seated: bool,
  /// True while they lie asleep by it, feet to the fire.
  pub asleep: bool,
}

impl Walker {
  /// The traveller's own number as JavaScript holds it: the same count, as a number that can be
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
