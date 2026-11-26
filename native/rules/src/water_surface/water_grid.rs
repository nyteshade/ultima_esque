//! The grid the water's surface is drawn as. Mirrors `waterGrid` and `snappedToGrid` in
//! `renderer/water-surface.js`.

use world::js_number::{min, round};

use crate::map_repeat::repeat_fitting;

/// The surface is drawn this many times as wide as the map, but no wider than
/// [`WATER_SPAN_MOST`]. Same value as `WATER_SPAN_SHARE` in water-surface.js.
pub const WATER_SPAN_SHARE: f64 = 1.2;

/// The widest the drawn surface is, in meters. Same value as `WATER_SPAN_MOST` in
/// water-surface.js.
pub const WATER_SPAN_MOST: f64 = 6000.0;

/// How many cells the drawn surface has along each side. Same value as `WATER_CELLS` in
/// water-surface.js.
pub const WATER_CELLS: u32 = 160;

/// The grid the surface is drawn as: [`WATER_CELLS`] cells each way, each of a size that
/// fits the map a whole number of times, so that the grid's corners can stay at fixed
/// places on a world that wraps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterGrid {
  /// How many cells there are each way.
  pub cells: u32,
  /// Size of one cell from west to east, in meters.
  pub across: f64,
  /// Size of one cell from north to south, in meters.
  pub along: f64,
}

impl WaterGrid {
  /// The grid for a map `width_of_map` meters from west to east and `depth_of_map` meters
  /// from north to south.
  #[must_use]
  pub fn of(width_of_map: f64, depth_of_map: f64) -> Self {
    let cell = min(width_of_map * WATER_SPAN_SHARE, WATER_SPAN_MOST) / f64::from(WATER_CELLS);

    Self {
      cells: WATER_CELLS,
      across: repeat_fitting(cell, width_of_map),
      along: repeat_fitting(cell, depth_of_map),
    }
  }

  /// Where the middle of the grid goes to follow `position`, in meters, along a side whose
  /// cells are `cell` meters: the nearest corner of a cell, so the grid's corners never
  /// slide over the swell.
  #[must_use]
  pub fn snapped(position: f64, cell: f64) -> f64 {
    round(position / cell) * cell
  }
}
