//! One frame's weather and light, as every way of drawing a frame takes them.

use std::time::Instant;

use render::SceneAir;
use rules::day_clock::DayClock;
use rules::daylight::Daylight;
use world::World;

use super::chimney_smoke::ChimneySmoke;
use super::hearth_smoke::HearthSmoke;
use super::weather_run::WeatherRun;
use super::weather_times::WeatherTimes;
use crate::bench::BenchFrame;
use crate::game_error::GameError;
use crate::outdoors::outdoors;
use crate::standpoint::Standpoint;

/// Milliseconds in a second, for the times the step keeps.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// How long a part of the step took since `since`, in milliseconds.
fn since(since: Instant) -> f64 {
  since.elapsed().as_secs_f64() * MILLISECONDS_PER_SECOND
}

/// Moves the weather of a run on by a frame of `dt` seconds and gives the light and the
/// haze the frame is drawn under: works out where `view` is seen from (in a picture
/// `aspect` wide over its height), steps `weather` there under `clock`'s daylight, lights
/// the frame by it (`outdoors`), and sends the chimneys' smoke up within the view's reach
/// and the hearths' up from the fires inside the rooms near the camera. What the frame then
/// draws of the weather is `weather.scene` with `smoke.scene(hearths.puffs())`.
///
/// This is the one place the window, a screenshot and a bench step their weather, so the
/// same options give the same weather in each.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`] when the world cannot be read where the
/// view is, or [`GameError::Render`] when a settlement near cannot be fitted to its ground.
pub fn weather_frame(
  world: &World,
  clock: &DayClock,
  view: &BenchFrame,
  aspect: f64,
  dt: f64,
  weather: &mut WeatherRun,
  (smoke, hearths): (&mut ChimneySmoke, &mut HearthSmoke),
) -> Result<(SceneAir, WeatherTimes), GameError> {
  let mut times = WeatherTimes::default();
  let began = Instant::now();
  let at = Standpoint::of(world, view, aspect)?;
  let daylight = Daylight::at(clock.hour, clock.days);
  let camera = &view.camera;

  weather.step(
    dt,
    &at,
    &daylight,
    [
      camera.east_meters,
      camera.height_meters,
      camera.south_meters,
    ],
  );

  let air = outdoors(world, clock, &at, &weather.now());
  times.weather = since(began);

  let (chimneys, fires) = smoke_frame(world, clock, view, weather, &air, (smoke, hearths))?;

  times.chimneys = chimneys;
  times.hearths = fires;

  Ok((air, times))
}

/// Sends the chimneys' smoke up within the view's reach and the hearths' up from the
/// fires inside the rooms near the camera, for the frame `weather_frame` has stepped
/// `weather` for and lit by `air`: the part of [`weather_frame`] that does so, and nothing
/// of the weather itself, which it leaves as it is. A picture calls it again once the view
/// is built, since the smoke is listed only from the chimneys and hearths already built.
/// Answers how long the chimneys and the hearths took, in milliseconds.
///
/// # Errors
///
/// [`GameError::Render`] when a settlement near cannot be fitted to its ground.
pub(crate) fn smoke_frame(
  world: &World,
  clock: &DayClock,
  view: &BenchFrame,
  weather: &WeatherRun,
  air: &SceneAir,
  (smoke, hearths): (&mut ChimneySmoke, &mut HearthSmoke),
) -> Result<(f64, f64), GameError> {
  let manifest = &world.manifest;
  let tile = manifest.tile_size_meters;
  let map_meters = (
    f64::from(manifest.width_tiles) * tile,
    f64::from(manifest.height_tiles) * tile,
  );
  let camera = &view.camera;
  let mut began = Instant::now();

  smoke.step(
    camera,
    map_meters,
    air.fog.far_meters,
    weather.seconds,
    air.wind,
    clock.hour,
  )?;

  let chimneys = since(began);

  began = Instant::now();
  hearths.step(camera, map_meters, weather.seconds)?;

  Ok((chimneys, since(began)))
}

/// Runs the weather of a run on by `seconds` before its first frame (`--weather-seconds`),
/// seen from where `view` is (in a picture `aspect` wide over its height) under `clock`'s
/// daylight: what lightning, shooting stars and a turn of the weather have done by then.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`] when the world cannot be read where the
/// view is.
pub fn weather_ahead(
  world: &World,
  clock: &DayClock,
  view: &BenchFrame,
  aspect: f64,
  seconds: f64,
  weather: &mut WeatherRun,
) -> Result<(), GameError> {
  let at = Standpoint::of(world, view, aspect)?;
  let camera = &view.camera;

  weather.run_ahead(
    seconds,
    &at,
    &Daylight::at(clock.hour, clock.days),
    [
      camera.east_meters,
      camera.height_meters,
      camera.south_meters,
    ],
  );

  Ok(())
}
