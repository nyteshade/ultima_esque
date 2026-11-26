//! The slow rise and fall of the sea's surface. Mirrors `SWELL`, `swellWaves`, `swellAt`
//! and `seaRiseAt` in `renderer/water-surface.js`.

use world::js_number::sin;

use crate::map_repeat::wave_number_fitting;
use crate::sea_ice::ice_cover;

/// How far the swell lifts and drops the surface for each unit of [`swell_at`], in
/// meters. Same value as `SWELL_HEIGHT` in water-surface.js.
pub const SWELL_HEIGHT: f64 = 0.13;

/// One of the waves the swell is the sum of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwellWave {
  /// How fast the wave's phase runs toward the east, in radians per meter.
  pub east: f64,
  /// How fast it runs toward the south, in radians per meter.
  pub south: f64,
  /// How fast the phase runs in time, in radians per second.
  pub rate: f64,
  /// The wave's share of the swell's height.
  pub weight: f64,
}

/// The three waves of the swell, with the wave numbers wanted; [`swell_waves`] fits them
/// to a map. Same values as `SWELL` in water-surface.js.
pub const SWELL: [SwellWave; 3] = [
  SwellWave {
    east: 0.031,
    south: 0.0,
    rate: 0.55,
    weight: 1.0,
  },
  SwellWave {
    east: 0.0,
    south: 0.024,
    rate: -0.41,
    weight: 0.8,
  },
  SwellWave {
    east: 0.047,
    south: 0.047,
    rate: 0.9,
    weight: 0.45,
  },
];

/// The most the swell lifts or drops the surface, in meters: every wave at its crest or
/// its trough at once. Mirrors `SWELL_MOST` in water-surface.js, summed in its order.
#[must_use]
pub fn swell_most() -> f64 {
  let mut weights = 0.0;

  for wave in SWELL {
    weights += wave.weight;
  }

  SWELL_HEIGHT * weights
}

/// A wave number wanted, fitted to a side of the map; a wave that does not run that way
/// at all (a wave number of zero) is left so.
fn fitted(per_meter: f64, map_meters: f64) -> f64 {
  if per_meter > 0.0 {
    wave_number_fitting(per_meter, map_meters)
  } else {
    0.0
  }
}

/// The swell's three waves as they run on a map `width_of_map` meters from west to east
/// and `depth_of_map` meters from north to south: [`SWELL`], with each wave number fitted
/// so that the wave repeats a whole number of times before the map wraps.
#[must_use]
pub fn swell_waves(width_of_map: f64, depth_of_map: f64) -> [SwellWave; 3] {
  SWELL.map(|wave| SwellWave {
    east: fitted(wave.east, width_of_map),
    south: fitted(wave.south, depth_of_map),
    ..wave
  })
}

/// The swell at a point (`x` meters east, `z` meters south) and a moment (`seconds`), as
/// a number to multiply [`SWELL_HEIGHT`] by: between minus and plus the sum of the waves'
/// weights.
#[must_use]
pub fn swell_at(x: f64, z: f64, seconds: f64, width_of_map: f64, depth_of_map: f64) -> f64 {
  let mut sum = 0.0;

  for wave in swell_waves(width_of_map, depth_of_map) {
    sum += wave.weight * sin(wave.east * x + wave.south * z + wave.rate * seconds);
  }

  sum
}

/// How far the sea's surface stands above mean sea level at a point and a moment, in
/// meters: the tide (`tide` meters above mean sea level) with the swell riding on it. Ice
/// lies still, so both die away as the sea freezes over.
#[must_use]
pub fn sea_rise_at(
  x: f64,
  z: f64,
  seconds: f64,
  tide: f64,
  width_of_map: f64,
  depth_of_map: f64,
) -> f64 {
  (swell_at(x, z, seconds, width_of_map, depth_of_map) * SWELL_HEIGHT + tide)
    * (1.0 - ice_cover(z, depth_of_map))
}
