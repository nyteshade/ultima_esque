//! Where a traveller is set down beside the stone a gate leads to. Mirrors `arrivalSpot`
//! in `renderer/gate-crossing.js`.

use std::f64::consts::PI;

use world::js_number::{cos, sin};

/// How far from the middle of the far stone the traveller is set down, in meters: outside
/// the gate's radius, so they stand clear of the gate they arrive at. Same value as
/// `ARRIVE_AWAY` in gate-crossing.js.
pub const ARRIVE_AWAY: f64 = 3.6;

/// How many ways round the stone are tried, evenly spaced, nearest the first way first.
/// Same value as `ARRIVE_WAYS` in gate-crossing.js.
pub const ARRIVE_WAYS: u32 = 16;

/// How many distances from the stone are tried. Same value as `ARRIVE_RINGS` in
/// gate-crossing.js.
pub const ARRIVE_RINGS: u32 = 6;

/// How much farther out each next distance is, in meters. Same value as `ARRIVE_STEP` in
/// gate-crossing.js.
pub const ARRIVE_STEP: f64 = 1.2;

/// Halves of a turn in a whole one, and the two a pair of ways, left and right, makes.
/// Same value as the `2`s in `arrivalSpot`.
const TWO: f64 = 2.0;

/// Where a traveller stands on arriving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arrival {
  /// Across the map, in tiles.
  pub x: f64,
  /// Down the map, in tiles.
  pub y: f64,
  /// The way they then face, in radians about the vertical: away from the stone.
  pub heading: f64,
}

/// Finds where a traveller is set down beside the stone a gate leads to: on the side
/// facing the way they were walking, so they walk on out of it, facing away from the
/// stone. `tile_size_meters` is the side of a tile; `stone` is where the stone stands, as
/// `(x, y)` in tiles; `heading` is the way the traveller faces, in radians about the
/// vertical, 0 facing down the map and a quarter turn across it; `standable` is true
/// where the traveller can stand: dry, open ground with nothing solid on it.
///
/// If the first spot will not do, the others at the same distance are tried, turning a
/// little farther to the left and to the right by turns until the far side is reached,
/// and then the same again farther out. `None` if nowhere round the stone will do, and
/// the gate then takes nobody.
pub fn arrival_spot(
  tile_size_meters: f64,
  stone: (f64, f64),
  heading: f64,
  standable: impl Fn(f64, f64) -> bool,
) -> Option<Arrival> {
  for ring in 0..ARRIVE_RINGS {
    let away = (ARRIVE_AWAY + f64::from(ring) * ARRIVE_STEP) / tile_size_meters;

    for way in 0..ARRIVE_WAYS {
      // 0, one step left, one right, two left, two right and so on round.
      let steps = if way % 2 == 1 {
        (f64::from(way) + 1.0) / TWO
      } else {
        -f64::from(way) / TWO
      };
      let facing = heading + steps / f64::from(ARRIVE_WAYS) * PI * TWO;
      let x = stone.0 + sin(facing) * away;
      let y = stone.1 + cos(facing) * away;

      if standable(x, y) {
        return Some(Arrival {
          x,
          y,
          heading: facing,
        });
      }
    }
  }

  None
}
