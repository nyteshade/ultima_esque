//! The sea at one moment: where its surface stands, for whatever floats in it or stands on
//! its ice. Mirrors `renderer/sea.js`.

use world::Manifest;

use super::surface::sea_surface_at;

/// The sea of a world at one moment. Whoever keeps the clock makes one a frame, and the
/// avatar, the floes, the rings, the bubbles and the picture then all take the same moment:
/// `Sea` in sea.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sea {
  /// How long the water has been moving, in seconds.
  pub seconds: f64,
  /// How far the tide stands above mean sea level, in meters (`crate::tide_height`).
  pub tide_meters: f64,
  /// How far the map runs from west to east, in meters.
  pub width_of_map: f64,
  /// How far the map runs from north to south, in meters.
  pub depth_of_map: f64,
}

impl Sea {
  /// The sea of the world `manifest` describes after `seconds` of moving, with the tide
  /// `tide_meters` above mean sea level. Mirrors `createSea` with its `seconds` and `tide`
  /// set.
  #[must_use]
  pub fn of(manifest: &Manifest, seconds: f64, tide_meters: f64) -> Self {
    let tile = manifest.tile_size_meters;

    Self {
      seconds,
      tide_meters,
      width_of_map: f64::from(manifest.width_tiles) * tile,
      depth_of_map: f64::from(manifest.height_tiles) * tile,
    }
  }

  /// How far the drawn surface stands above mean sea level at a point `x` meters east and
  /// `z` meters south, at this moment, in meters: the tide with the swell on it, less where
  /// the sea is frozen. Mirrors `riseAt`.
  #[must_use]
  pub fn rise_at(&self, x: f64, z: f64) -> f64 {
    sea_surface_at(
      x,
      z,
      self.seconds,
      self.tide_meters,
      self.width_of_map,
      self.depth_of_map,
    )
  }
}
