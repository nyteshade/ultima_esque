//! The light, the haze and the reach of the view for one frame.

use render::{Camera, SceneAir};
use rules::ZOOM_FAR_TILES;
use rules::atmosphere::{Air, Conditions};
use rules::day_clock::DayClock;
use rules::daylight::Daylight;
use rules::fog::{Fog, arid_of, mist};
use rules::interiors::hours::abed;
use rules::models::lamp_glow::{glass_color, lamp_glow, window_glow};
use rules::underwater::{sea_light, underwater_color, underwater_haze};
use rules::water_surface::Sea;
use rules::whereabouts::whereabouts;
use world::{World, WorldSampler};

use crate::bench::BenchFrame;
use crate::game_error::GameError;

/// How hard the wind blows through leaves and grass on a clear day, 0–1. Same value as the
/// `uniform(0.2)` of `foliageWind` in `renderer/models/foliage.js`, which is what the
/// browser version's leaves feel until the weather says otherwise; the weather of phase 6
/// takes this over.
const STILL_DAY_WIND: f64 = 0.2;

/// What a frame is drawn under at `clock`'s hour: the sun or the moon, the sky's light, the
/// haze and its morning mist, as the browser version's frame works them out from where the
/// avatar stands. The weather is clear until phase 6 draws the others. `aspect` is the
/// picture's width over its height.
///
/// The free camera has no avatar: the place is then the camera's own, and it is taken to
/// look as far as the widest zoom does, the distance from which the view spans
/// `ZOOM_FAR_TILES` tiles.
///
/// A camera below the sea's surface as it is drawn where the camera is, which the tide and
/// the swell of the frame's water carry above and below mean sea level, sees the world from
/// under the sea:
/// everything fades into the water's own colour within a few tens of meters, the light is
/// what the water leaves of it, and there is no sky. The water hides what is further than
/// its sight beyond the avatar, so that the avatar itself stays in view from wherever its
/// camera is; the free camera follows nothing, and sees just the water's sight from itself.
///
/// This is the one place the three ways of drawing a frame (the window, a screenshot and a
/// bench) get their light from, so the same hour gives the same picture in each.
///
/// # Errors
///
/// [`GameError::World`] when the world's grids are not square, or [`GameError::Rules`] when
/// there is no terrain to read where the viewer is.
pub fn outdoors(
  world: &World,
  clock: &DayClock,
  frame: &BenchFrame,
  aspect: f64,
) -> Result<SceneAir, GameError> {
  let manifest = &world.manifest;
  let tile = manifest.tile_size_meters;
  let sampler = WorldSampler::new(world)?;
  let (x, y, altitude, distance) = match frame.follows {
    Some(avatar) => (
      avatar.x_tiles,
      avatar.y_tiles,
      avatar.altitude_meters,
      avatar.distance_meters,
    ),
    None => (
      frame.camera.east_meters / tile,
      frame.camera.south_meters / tile,
      frame.camera.height_meters,
      // Half the widest zoom's width, seen at the edge of the view.
      ZOOM_FAR_TILES * tile * 0.5 / Camera::half_extents(aspect).0,
    ),
  };
  let here = whereabouts(manifest, &sampler, x, y, altitude)?;
  let dry = arid_of(here.terrain);
  let conditions = Conditions::CLEAR;
  let daylight = Daylight::at(clock.hour, clock.days);
  // No lightning in clear weather.
  let air = Air::under(&daylight, &conditions, 0.0, dry);
  // Snow fields have no blown sand, as `dusty` in atmosphere.js has it; the haze of the
  // view takes the dust of the air as it is.
  let map_width = f64::from(manifest.width_tiles) * tile;
  let camera = &frame.camera;
  let surface = manifest.sea_level * tile
    + Sea::of(manifest, frame.water.seconds, frame.water.tide_meters)
      .rise_at(camera.east_meters, camera.south_meters);
  let under_sea = camera.height_meters < surface;
  let (fog, haze_color, light_color) = if under_sea {
    (
      underwater_haze(frame.follows.map_or(0.0, |avatar| avatar.distance_meters)),
      underwater_color(air.dim),
      sea_light(daylight.light_color),
    )
  } else {
    (
      Fog::outdoors(
        distance,
        conditions.visibility,
        mist(clock.hour, dry, here.freezing),
        air.dust,
        map_width,
      ),
      air.haze,
      daylight.light_color,
    )
  };

  Ok(SceneAir {
    daylight,
    air,
    gray: conditions.gray,
    fog,
    haze_color,
    light_color,
    under_sea,
    view_distance_meters: distance,
    wind: STILL_DAY_WIND,
    glass_color: glass_color(daylight.day),
    window_glow: window_glow(lamp_glow(daylight.day), abed(clock.hour)),
  })
}
