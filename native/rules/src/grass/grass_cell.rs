//! The size of one cell of ground cover on a map. Mirrors `grassCell` and `coverBounds` in
//! `renderer/grass/grass-cover.js`.

use world::Manifest;
use world::js_number::{hypot, max};

use super::cell_cover::{BOUNDS_SHARE, CELL, CoverBounds};
use crate::map_repeat::repeat_fitting;

/// The middle of a cell is this share of its side from its corner, and the middle of its
/// heights this share of their sum. Same value as the `/ 2`s in `coverBounds`.
const HALVES: f64 = 2.0;

/// The size of one cell of ground cover on a map: the nearest to [`CELL`] that fits the
/// map a whole number of times each way, as [`repeat_fitting`] fits the sea's patterns, so
/// that the cells repeat with the map and the ground cover a whole map on is the same
/// ground cover. On a map whose size [`CELL`] divides, as Meridian's 5120 m, it is
/// [`CELL`] exactly. `GrassCell` in grass-cover.js.
///
/// ```
/// use rules::grass::{CELL, GrassCell};
///
/// // 60 m is seven and a half cells of 8 m: eight cells of 7.5 m fit it.
/// let cell = GrassCell::fitting(60.0, 5120.0);
///
/// assert_eq!([cell.width, cell.depth], [7.5, CELL]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrassCell {
  /// How far one cell runs east, in meters.
  pub width: f64,
  /// How far it runs south, in meters.
  pub depth: f64,
}

impl GrassCell {
  /// A cell of the size wanted, [`CELL`] each way: the cell of any map that size divides,
  /// and of no other.
  pub const WANTED: Self = Self {
    width: CELL,
    depth: CELL,
  };

  /// The cell of the map `manifest` describes. Mirrors `grassCell`.
  #[must_use]
  pub fn of(manifest: &Manifest) -> Self {
    let tile = manifest.tile_size_meters;

    Self::fitting(
      f64::from(manifest.width_tiles) * tile,
      f64::from(manifest.height_tiles) * tile,
    )
  }

  /// The cell of a map that runs `width_of_map` meters east and `depth_of_map` meters
  /// south before it repeats.
  #[must_use]
  pub fn fitting(width_of_map: f64, depth_of_map: f64) -> Self {
    Self {
      width: repeat_fitting(CELL, width_of_map),
      depth: repeat_fitting(CELL, depth_of_map),
    }
  }

  /// The sphere that holds everything a cell grows between its lowest root, `low`, and the
  /// height its tallest clump can reach, `high`, both in meters: [`BOUNDS_SHARE`] of the
  /// reach of the cell's longer side and its height, which is never less than half the
  /// box's corner-to-corner reach. Mirrors `coverBounds`.
  #[must_use]
  pub fn bounds(self, low: f64, high: f64) -> CoverBounds {
    CoverBounds {
      middle: [
        self.width / HALVES,
        (low + high) / HALVES,
        self.depth / HALVES,
      ],
      radius: hypot(max(self.width, self.depth), high - low) * BOUNDS_SHARE,
    }
  }
}
