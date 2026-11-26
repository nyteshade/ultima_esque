//! How large each of the ground's grains is laid on a map.

use rules::map_repeat::repeat_fitting;
use rules::shore::DETAIL_TILE;

/// Size of one repeat of the rock's grain, in meters, along each of the three ways it is
/// laid on. Same value as the `12.8` of `float(1 / 12.8)` in ground-material.js.
const ROCK_TILE: f64 = 12.8;

/// The size of one repeat of each grain on a map, in meters.
///
/// ground-material.js lays the grass's, the sand's and the soil's grain by each chunk's
/// texture coordinates, a repeat every `DETAIL_TILE` meters, and the rock's by where the
/// point is in the world, a repeat every 12.8 m: both divide Meridian's width, so neither
/// jumps where the map wraps. Here each is fitted to the map (`repeat_fitting`), which
/// gives the same sizes on Meridian and no jump on a map of any other size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrainSpans {
  /// One repeat of the grass's, the sand's and the soil's grain: east, then south.
  pub detail: [f64; 2],
  /// One repeat of the rock's grain: east, up, then south. Height does not wrap, so the
  /// repeat upward is the size wanted itself.
  pub rock: [f64; 3],
}

impl GrainSpans {
  /// The spans on a map that runs `map_meters` east and south before it wraps, both above
  /// zero.
  #[must_use]
  pub fn on(map_meters: (f64, f64)) -> Self {
    let (width, depth) = map_meters;

    Self {
      detail: [
        repeat_fitting(DETAIL_TILE, width),
        repeat_fitting(DETAIL_TILE, depth),
      ],
      rock: [
        repeat_fitting(ROCK_TILE, width),
        ROCK_TILE,
        repeat_fitting(ROCK_TILE, depth),
      ],
    }
  }
}
