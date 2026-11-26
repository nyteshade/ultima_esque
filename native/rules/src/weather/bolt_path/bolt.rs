//! The bolt of one strike: a trunk and one fork, and where it stands in the world.

use world::js_number::{cos, element, min, sin};

use super::ribbon::{BOLT_POINTS, BoltPoint, HALF, lay};

/// How far away a bolt is drawn at its nearest, in meters. Same value as `BOLT_NEAR` in
/// bolt-path.js.
pub const BOLT_NEAR: f64 = 900.0;

/// How far away a bolt is drawn at its farthest, in meters. Same value as `BOLT_FAR`.
pub const BOLT_FAR: f64 = 2400.0;

/// Thunder that follows after this long, in seconds, or longer puts the bolt at its
/// farthest. Same value as `FAR_THUNDER`.
pub const FAR_THUNDER: f64 = 3.9;

/// Height a bolt starts from, in meters above its foot. Same value as `BOLT_TOP`.
pub const BOLT_TOP: f64 = 620.0;

/// How far below the eye a bolt's foot is put, in meters, so it ends behind the land.
/// Same value as `BOLT_FOOT_BELOW_EYE`.
pub const BOLT_FOOT_BELOW_EYE: f64 = 20.0;

/// How far below its foot the trunk runs on, in meters. Same value as `TRUNK_OVERRUN`.
const TRUNK_OVERRUN: f64 = 40.0;

/// Half a bolt's thickness at its top, as a share of how far off it is, so every bolt
/// looks as thick. Same value as `WIDTH_PER_METER`.
const WIDTH_PER_METER: f64 = 0.0035;

/// The farthest the trunk leans over its whole fall, either way, in meters. Same value
/// as `TRUNK_LEAN`.
const TRUNK_LEAN: f64 = 240.0;

/// The farthest the fork leans over its whole fall, either way, in meters. Same value as
/// `FORK_LEAN`.
const FORK_LEAN: f64 = 420.0;

/// The first kink of the trunk the fork may leave it at. Same value as `FORK_FIRST_KINK`.
const FORK_FIRST_KINK: f64 = 3.0;

/// How many kinks, from that one down, the fork may leave the trunk at. Same value as
/// `FORK_KINKS`.
const FORK_KINKS: f64 = 5.0;

/// The fork falls this share of the height it starts at. Same value as `FORK_FALL`.
const FORK_FALL: f64 = 0.45;

/// The fork is this share as thick as the trunk. Same value as `FORK_WIDTH`.
const FORK_WIDTH: f64 = 0.5;

/// A whole turn, in radians. Same value as `Math.PI * 2`.
const TURN: f64 = std::f64::consts::PI * 2.0;

/// The bolt seen when lightning strikes: a jagged line from the cloud to the ground
/// somewhere off in the distance, with one fork. The list of points is the rule; whoever
/// draws it lays a ribbon [`BoltPoint::half`] to either side of each.
#[derive(Debug, Clone, PartialEq)]
pub struct Bolt {
  /// How far off the bolt falls, in meters.
  pub away: f64,
  /// Which way it lies from the eye, in radians: 0 is south (+z), a quarter turn is east
  /// (+x). The bolt is also turned by this about the upright axis, so its kinks lie
  /// across the line of sight.
  pub bearing: f64,
  /// The trunk's points from the cloud down.
  pub trunk: [BoltPoint; BOLT_POINTS],
  /// The fork's points; its first is a point of the trunk.
  pub fork: [BoltPoint; BOLT_POINTS],
}

impl Bolt {
  /// Draws the bolt of one strike. `seconds` is the delay before the strike's thunder:
  /// thunder that follows sooner means a bolt that fell nearer. `random` is a source of
  /// numbers from 0 up to but not 1, drawn from in the order `layBolt` draws: the
  /// bearing, the trunk's lean, the trunk's kinks, where the fork leaves, the fork's
  /// lean, the fork's kinks.
  pub fn lay(seconds: f64, random: &mut impl FnMut() -> f64) -> Self {
    let away = BOLT_NEAR + (BOLT_FAR - BOLT_NEAR) * min(1.0, seconds / FAR_THUNDER);
    let bearing = random() * TURN;
    let width = away * WIDTH_PER_METER;
    let trunk_lean = (random() - HALF) * TRUNK_LEAN;
    let trunk = lay(
      random,
      0.0,
      BOLT_TOP,
      BOLT_TOP + TRUNK_OVERRUN,
      width,
      trunk_lean,
    );
    let [top, ..] = trunk;
    // The kink is always one of the trunk's; the top stands in only to make this total.
    let branch = element(&trunk, FORK_FIRST_KINK + (random() * FORK_KINKS).floor()).unwrap_or(top);
    let fork_lean = (random() - HALF) * FORK_LEAN;
    let fork = lay(
      random,
      branch.across,
      branch.height,
      branch.height * FORK_FALL,
      width * FORK_WIDTH,
      fork_lean,
    );

    Self {
      away,
      bearing,
      trunk,
      fork,
    }
  }

  /// Where the bolt stands in the world for an eye at the given place, in meters east,
  /// up and south: the bolt's foot, which its points are measured from.
  #[must_use]
  pub fn foot(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
    [
      x + sin(self.bearing) * self.away,
      y - BOLT_FOOT_BELOW_EYE,
      z + cos(self.bearing) * self.away,
    ]
  }
}
