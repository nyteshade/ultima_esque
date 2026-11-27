//! The light, the haze and the reach of the view for one frame.

use render::SceneAir;
use rules::atmosphere::Air;
use rules::day_clock::DayClock;
use rules::daylight::Daylight;
use rules::fog::{Fog, mist};
use rules::interiors::hours::abed;
use rules::models::lamp_glow::{glass_color, lamp_glow, window_glow};
use rules::underwater::{sea_light, underwater_color, underwater_haze};
use world::World;

use crate::standpoint::Standpoint;
use crate::weather::WeatherNow;

/// What a frame is drawn under at `clock`'s hour and in `weather`, seen from `at`: the sun
/// or the moon, the sky's light, the haze and its morning mist, as the browser version's
/// frame works them out from where the avatar stands. The weather dims the sun and the
/// sky, grays the haze, shortens the sight, lifts sand in dry country and lights everything
/// for the moment of a flash (`rules::atmosphere::Air`); its wind moves leaves and grass.
///
/// A camera under the sea's surface (`Standpoint::under_sea`) sees the world from under
/// the sea: everything fades into the water's own colour within a few tens of meters, the
/// light is what the water leaves of it, and there is no sky. The water hides what is
/// further than its sight beyond the avatar, so that the avatar itself stays in view from
/// wherever its camera is; the free camera follows nothing, and sees just the water's sight
/// from itself.
///
/// This is the one place the three ways of drawing a frame (the window, a screenshot and a
/// bench) get their light from, so the same hour and weather give the same picture in each.
#[must_use]
pub fn outdoors(
  world: &World,
  clock: &DayClock,
  at: &Standpoint,
  weather: &WeatherNow,
) -> SceneAir {
  let manifest = &world.manifest;
  let tile = manifest.tile_size_meters;
  let conditions = &weather.conditions;
  let daylight = Daylight::at(clock.hour, clock.days);
  let air = Air::under(&daylight, conditions, weather.flash, at.dry);
  // Snow fields have no blown sand, as `dusty` in atmosphere.js has it; the haze of the
  // view takes the dust of the air as it is.
  let map_width = f64::from(manifest.width_tiles) * tile;
  let (fog, haze_color, light_color) = if at.under_sea {
    (
      underwater_haze(at.behind_meters),
      underwater_color(air.dim),
      sea_light(daylight.light_color),
    )
  } else {
    (
      Fog::outdoors(
        at.distance_meters,
        conditions.visibility,
        mist(clock.hour, at.dry, at.freezing),
        air.dust,
        map_width,
      ),
      air.haze,
      daylight.light_color,
    )
  };

  SceneAir {
    daylight,
    air,
    gray: conditions.gray,
    fog,
    haze_color,
    light_color,
    under_sea: at.under_sea,
    view_distance_meters: at.distance_meters,
    wind: conditions.wind,
    glass_color: glass_color(daylight.day),
    window_glow: window_glow(lamp_glow(daylight.day), abed(clock.hour)),
  }
}
