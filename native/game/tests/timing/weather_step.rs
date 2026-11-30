//! The first ask of each part of the weather and lights step in a town the avatar has just
//! walked into: every part answers in a few milliseconds, and nothing is laid out or built
//! on the frame's own thread.
//!
//! A frame in a play session spent 297 ms in this step once in five minutes, the first time
//! the avatar walked into a town. The step's parts are timed here on their first ask, with
//! the land as the window has it: a cold land, and the chunk builder's threads building the
//! chunks round the camera while the frame runs.

use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use game::{
  BenchPilot, BenchRoute, ChimneySmoke, HearthSmoke, Land, LandSolids, RoomLights, Standpoint,
  WeatherOptions, WeatherRun, weather_frame,
};
use render::ThingSource;
use rules::day_clock::DayClock;

use crate::meridian::meridian;
use crate::places::chunk_holding;

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// The tide at mean sea level, in meters above it: no shipped walk turns on the tide.
const MEAN_TIDE: f64 = 0.0;

/// One frame at sixty a second.
const FRAME: f64 = 1.0 / 60.0;

/// The most any one part of the step may take on its first ask in a town, in milliseconds:
/// half a refresh at 60 Hz, so that the step never costs a frame its refresh.
const MOST_MILLISECONDS: f64 = 8.0;

/// The walk through the walled town that comes first by name, from this crate's folder
/// (`native/game`).
const TOWN_ROUTE: &str = "../bench/routes/through-a-town-on-foot.json";

/// How long a part of the step took since `since`, in milliseconds.
fn millis(since: Instant) -> f64 {
  since.elapsed().as_secs_f64() * 1000.0
}

/// The first ask of each part of the step, in milliseconds, as the frame makes them: the
/// weather, the chimneys' smoke, the hearths' smoke and the rooms' lights.
#[derive(Debug, Clone, Copy, PartialEq)]
struct FirstAsks {
  /// The weather's own step and the light it gives the frame.
  weather: f64,
  /// The chimneys' smoke.
  chimneys: f64,
  /// The smoke of the fires inside the rooms near the camera.
  hearths: f64,
  /// The lamps and the rooms near the camera.
  lights: f64,
}

impl FirstAsks {
  /// The slowest of the parts, in milliseconds.
  fn slowest(&self) -> f64 {
    self
      .weather
      .max(self.chimneys)
      .max(self.hearths)
      .max(self.lights)
  }
}

#[test]
fn the_first_ask_of_each_part_of_the_weather_and_lights_step_in_a_town_is_quick() {
  let world = meridian();
  let land = Arc::new(Land::new(world.clone(), 1.0));
  // The window's own solids: a chunk not built yet is built on a thread of its own.
  let solids = Arc::new(LandSolids::of_land(&world, &land).built_aside());
  let route = BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(TOWN_ROUTE)).unwrap();
  let mut pilot = BenchPilot::new(route, world.clone(), Some(solids), ASPECT, MEAN_TIDE).unwrap();
  let clock = DayClock::at_hour(21.0);
  let mut weather: Option<WeatherRun> = None;
  let mut smoke = ChimneySmoke::new(Some(Arc::clone(&land)));
  let mut hearths = HearthSmoke::new(Some(Arc::clone(&land)));
  let mut lights = RoomLights::new(Some(Arc::clone(&land)));
  let mut first: Option<FirstAsks> = None;
  let mut worst = 0.0_f64;

  // The terrain builder's threads, as the window has them: they build the chunks round the
  // camera while the frame runs, and the frame never waits for one.
  let builder = {
    let land = Arc::clone(&land);
    let [x, y] = crate::places::route_waypoints(TOWN_ROUTE)[0];
    let centre = chunk_holding(x, y);
    let (across, down) = crate::places::chunks_across();

    thread::spawn(move || {
      let mut built = 0;

      for dy in -1..=1 {
        for dx in -1..=1 {
          // A chunk of the map, one ring round the town's own: the map wraps, so a
          // column or row past its edge is the one at the other edge.
          let column = (i64::from(centre.cx) + dx).rem_euclid(i64::from(across));
          let row = (i64::from(centre.cy) + dy).rem_euclid(i64::from(down));
          let chunk = render::ChunkCoord {
            cx: u32::try_from(column).unwrap(),
            cy: u32::try_from(row).unwrap(),
          };

          if land.chunk(chunk).is_ok() {
            built += 1;
          }
        }
      }

      built
    })
  };

  while let Some(view) = pilot.next_frame().unwrap() {
    let began = Instant::now();
    let at = Standpoint::of(&world, &view, ASPECT).unwrap();
    let standpoint = millis(began);

    let began = Instant::now();
    let weather = weather.get_or_insert_with(|| WeatherRun::new(&WeatherOptions::default(), &at));
    let mut weather_ms = millis(began);

    let began = Instant::now();
    let (air, times) = weather_frame(
      &world,
      &clock,
      &view,
      ASPECT,
      FRAME,
      weather,
      (&mut smoke, &mut hearths),
    )
    .unwrap();
    weather_ms += millis(began);

    let began = Instant::now();

    lights
      .step(
        &view.camera,
        (clock.hour, view.water.seconds),
        air.daylight.day,
        weather.now().conditions.sun,
      )
      .unwrap();

    let lights_ms = millis(began);
    let asks = FirstAsks {
      weather: weather_ms,
      chimneys: times.chimneys,
      hearths: times.hearths,
      lights: lights_ms,
    };

    first.get_or_insert(asks);
    worst = worst.max(asks.slowest() + standpoint);

    // The step is timed on every frame of the walk, so a part that is slow on any frame is
    // caught, not only on the first.
    assert!(
      asks.slowest() + standpoint <= MOST_MILLISECONDS,
      "frame {}: the step took {:.1} ms, of which weather {:.1}, chimneys {:.1}, hearths \
       {:.1}, lights {:.1}, standpoint {standpoint:.1}",
      pilot.summary(),
      asks.slowest() + standpoint,
      asks.weather,
      asks.chimneys,
      asks.hearths,
      asks.lights
    );
  }

  let first = first.expect("the walk drew a frame");
  let built = builder.join().unwrap();

  assert!(built > 0, "the builder built no chunk");
  assert!(
    first.slowest() <= MOST_MILLISECONDS,
    "the first ask in a town took {first:?}, worst {worst:.1} ms"
  );
}
