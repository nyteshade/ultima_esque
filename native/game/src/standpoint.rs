//! Where a frame is seen from, as the light and the weather ask it.

use render::Camera;
use rules::ZOOM_FAR_TILES;
use rules::fog::arid_of;
use rules::water_surface::Sea;
use rules::whereabouts::whereabouts;
use world::{World, WorldSampler};

use crate::bench::BenchFrame;
use crate::game_error::GameError;

/// Where a frame is seen from and what the country there is like: what the light, the haze
/// and the weather of the frame are worked out for. The browser version's frame works the
/// same out from where the avatar stands (`whereabouts` in main.js).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standpoint {
  /// How far the camera is from what it looks at, in meters: the camera rig's distance
  /// behind the avatar, or for the free camera, which follows nothing, the widest zoom's.
  pub distance_meters: f64,
  /// How far behind the avatar the camera is, in meters; 0 for the free camera. The water
  /// lets the eye see that much further than its own sight, so the avatar stays in view.
  pub behind_meters: f64,
  /// How dry the country is, 0–1 (`rules::fog::arid_of`).
  pub dry: f64,
  /// Whether what falls there is snow (`rules::whereabouts`).
  pub freezing: bool,
  /// How far toward a pole it is, 0 at the equator to 1 at a pole.
  pub latitude: f64,
  /// Whether the camera is below the sea's surface as it is drawn where the camera is,
  /// which the tide and the swell of the frame's water carry above and below mean sea
  /// level: the world is then seen from under the sea, with no sky.
  pub under_sea: bool,
  /// Whether the avatar the camera follows is in a room of a building, the camera with
  /// it: under a roof, where no rain falls and the sky is out of sight.
  pub under_roof: bool,
}

impl Standpoint {
  /// Where `frame` is seen from, in a picture `aspect` wide over its height: the avatar's
  /// place when the camera follows one, else the camera's own.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, or [`GameError::Rules`]
  /// when there is no terrain to read where the viewer is.
  pub fn of(world: &World, frame: &BenchFrame, aspect: f64) -> Result<Self, GameError> {
    let manifest = &world.manifest;
    let tile = manifest.tile_size_meters;
    let sampler = WorldSampler::new(world)?;
    let camera = &frame.camera;
    let (x, y, altitude, distance) = match frame.follows {
      Some(avatar) => (
        avatar.x_tiles,
        avatar.y_tiles,
        avatar.altitude_meters,
        avatar.distance_meters,
      ),
      None => (
        camera.east_meters / tile,
        camera.south_meters / tile,
        camera.height_meters,
        // Half the widest zoom's width, seen at the edge of the view.
        ZOOM_FAR_TILES * tile * 0.5 / Camera::half_extents(aspect).0,
      ),
    };
    let here = whereabouts(manifest, &sampler, x, y, altitude)?;
    let surface = manifest.sea_level * tile
      + Sea::of(manifest, frame.water.seconds, frame.water.tide_meters)
        .rise_at(camera.east_meters, camera.south_meters);

    Ok(Self {
      distance_meters: distance,
      behind_meters: frame.follows.map_or(0.0, |avatar| avatar.distance_meters),
      dry: arid_of(here.terrain),
      freezing: here.freezing,
      latitude: here.latitude,
      under_sea: camera.height_meters < surface,
      under_roof: frame.follows.is_some_and(|avatar| avatar.indoors),
    })
  }
}
