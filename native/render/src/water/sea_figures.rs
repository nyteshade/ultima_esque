//! The figures of one world's sea: what is fixed while the world is, and where each of its
//! patterns stands at a moment.

use std::f64::consts::TAU;

use rules::color::{Rgb, srgb_to_linear};
use rules::shore::{CAUSTIC_DRIFT, CAUSTIC_WAYS, LAP_RATE};
use rules::water_surface::{
  DEFAULT_COLOR, DEFAULT_OPACITY, SwellWave, WAVE_DRIFT, WaterGrid, swell_waves, wave_tile,
};
use world::Manifest;

use crate::camera::Camera;
use crate::render_error::RenderError;

/// The terrain whose `water` entry says what colour the sea is and how much it hides. Same
/// value as the `'water'` in `createWater` in water.js.
const WATER_TERRAIN: &str = "water";

/// The middle of the drawn surface is this share of its span from its edge. Same value as
/// the `0.5` a `PlaneGeometry`'s texture coordinates give the middle of the plane.
const MIDDLE: f64 = 0.5;

/// The sea of one world, as water.js sets it up from the manifest: plain numbers, worked
/// out without a GPU. The patterns laid over the world are each fitted to repeat a whole
/// number of times before the map wraps (`rules::map_repeat`), so every one is the same a
/// whole map further on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeaFigures {
  /// How far the map runs from west to east and from north to south, in meters.
  pub map_meters: (f64, f64),
  /// Height of mean sea level, in meters.
  pub sea_level_meters: f64,
  /// The grid the surface is drawn as.
  pub grid: WaterGrid,
  /// The swell's three waves, fitted to the map.
  pub swell: [SwellWave; 3],
  /// Size of one repeat of the small-wave pattern from west to east and from north to
  /// south, in meters.
  pub wave_tile: [f64; 2],
  /// The water's own colour, in linear light.
  pub color: Rgb,
  /// How much the water hides the bed, 0–1, before the angle it is seen at is counted.
  pub opacity: f64,
}

impl SeaFigures {
  /// The sea of the world `manifest` describes. Its colour and opacity are those of the
  /// terrain called `water`, or water.js's defaults in a world with none.
  ///
  /// # Errors
  ///
  /// [`RenderError::World`] when that terrain's water colour is not `#rrggbb`.
  pub fn of(manifest: &Manifest) -> Result<Self, RenderError> {
    let tile = manifest.tile_size_meters;
    let (width, depth) = (
      f64::from(manifest.width_tiles) * tile,
      f64::from(manifest.height_tiles) * tile,
    );
    let terrain = manifest
      .terrains
      .iter()
      .find(|terrain| terrain.id == WATER_TERRAIN);
    let color = match terrain {
      Some(terrain) => terrain.water_rgb()?,
      None => None,
    };

    Ok(Self {
      map_meters: (width, depth),
      sea_level_meters: manifest.sea_level * tile,
      grid: WaterGrid::of(width, depth),
      swell: swell_waves(width, depth),
      wave_tile: [wave_tile(width), wave_tile(depth)],
      color: srgb_to_linear(color.unwrap_or(DEFAULT_COLOR)),
      opacity: terrain
        .and_then(|terrain| terrain.water.as_ref())
        .map_or(DEFAULT_OPACITY, |water| water.opacity),
    })
  }

  /// How far each of the swell's waves has run after `seconds`, in radians, kept within a
  /// turn of zero so that it stays exact as a single-precision float however long the
  /// program has run. Mirrors `roller.phase.value` in water.js.
  #[must_use]
  pub fn swell_phases(&self, seconds: f64) -> [f64; 3] {
    self.swell.map(|wave| (wave.rate * seconds) % TAU)
  }

  /// How far the shore's lapping has run after `seconds`, in radians, within a turn.
  /// Mirrors `time.mul(LAP.rate)` in ground-material.js.
  #[must_use]
  pub fn lap_phase(seconds: f64) -> f64 {
    (LAP_RATE * seconds) % TAU
  }

  /// What is added to a place's position in the small-wave pattern after `seconds`, in
  /// repeats across and up the pattern as three.js counts them, each within one repeat of
  /// zero: the pattern's drift, and the part the drawn plane's own texture coordinates
  /// contribute in water.js, half the plane's span in repeats. With it a place reads the
  /// texel it reads in the browser.
  #[must_use]
  pub fn wave_drift(&self, seconds: f64) -> [f64; 2] {
    let cells = f64::from(self.grid.cells);
    let spans = [self.grid.across * cells, self.grid.along * cells];

    [0, 1]
      .map(|axis| (MIDDLE * spans[axis] / self.wave_tile[axis] + seconds * WAVE_DRIFT[axis]) % 1.0)
  }

  /// How far each of the two patterns of the seabed's net of light has drifted after
  /// `seconds`, in repeats, each within one repeat of zero: the first pattern east and
  /// south, then the second. Mirrors `swim.mul(east)` and `swim.mul(south)` in
  /// ground-material.js.
  #[must_use]
  pub fn caustic_drift(seconds: f64) -> [f64; 4] {
    let [[first_east, first_south], [second_east, second_south]] = CAUSTIC_WAYS;

    [first_east, first_south, second_east, second_south]
      .map(|way| (CAUSTIC_DRIFT * seconds * way) % 1.0)
  }

  /// Where the middle of the drawn surface goes relative to `camera`, in meters east and
  /// south: the nearest corner of a cell of the grid, never more than half a cell away.
  #[must_use]
  pub fn grid_offset(&self, camera: &Camera) -> [f64; 2] {
    [
      WaterGrid::snapped(camera.east_meters, self.grid.across) - camera.east_meters,
      WaterGrid::snapped(camera.south_meters, self.grid.along) - camera.south_meters,
    ]
  }
}
