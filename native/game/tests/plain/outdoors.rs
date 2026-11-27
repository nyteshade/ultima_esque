//! The light a frame is drawn under, over the real Meridian world.

use game::{BenchFrame, Followed, FrameWater, Standpoint, WeatherNow, outdoors};
use render::{Camera, SceneAir};
use rules::day_clock::DayClock;
use rules::tide_height::tide_at;
use rules::underwater::{sea_light, underwater_color, underwater_haze};
use rules::water_surface::SurfaceState;
use rules::water_surface::{Sea, sea_surface_at};

use super::meridian::meridian;

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// A free camera over the given tile.
fn flying_over(x: f64, y: f64) -> BenchFrame {
  BenchFrame {
    camera: Camera::new(x * 10.0, 200.0, y * 10.0, 0.0, 0.0),
    figure: None,
    follows: None,
    water: FrameWater::unmarked(0.0, MEAN_TIDE),
    gate: game::GateFrame::default(),
  }
}

/// The light of `frame` at `clock`'s hour on a clear day, as every way of drawing a frame
/// works it out: from where the frame is seen from.
fn clear_air(world: &world::World, clock: &DayClock, frame: &BenchFrame) -> SceneAir {
  outdoors(
    world,
    clock,
    &Standpoint::of(world, frame, ASPECT).unwrap(),
    &WeatherNow::CLEAR,
  )
}

/// The tide at mean sea level, in meters above it, for the tests the tide is no part of.
const MEAN_TIDE: f64 = 0.0;

/// A place out on Meridian's open sea, in tiles, where the bed is 15 m down.
const OPEN_SEA: (f64, f64) = (280.0, 200.0);

/// A free camera over [`OPEN_SEA`], `height` meters above mean sea level, after the water
/// has moved for `seconds`, with the tide of `hour`.
fn over_the_sea(height: f64, hour: f64, seconds: f64) -> BenchFrame {
  let mut frame = flying_over(OPEN_SEA.0, OPEN_SEA.1);

  frame.camera.height_meters = height;
  frame.water = FrameWater::unmarked(seconds, tide_at(hour));

  frame
}

#[test]
fn the_free_camera_looks_as_far_as_the_widest_zoom_and_never_past_the_far_side_of_the_map() {
  let world = meridian();
  let air = clear_air(&world, &DayClock::at_hour(12.0), &flying_over(88.0, 104.0));
  let map_meters = f64::from(world.manifest.width_tiles) * world.manifest.tile_size_meters;

  // 64 tiles of 10 m seen across a view 45 degrees tall at this shape.
  assert!((air.view_distance_meters - 499.3).abs() < 0.5, "{air:?}");
  assert!(air.fog.near_meters < air.fog.far_meters);
  assert!(air.fog.far_meters <= map_meters * 0.4);
  assert_eq!(air.gray.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn the_avatars_camera_looks_as_far_as_its_rig_holds_it() {
  let world = meridian();
  let mut frame = flying_over(88.0, 104.0);

  frame.follows = Some(Followed {
    x_tiles: 88.0,
    y_tiles: 104.0,
    altitude_meters: 20.0,
    distance_meters: 48.0,
    indoors: false,
  });

  let air = clear_air(&world, &DayClock::at_hour(12.0), &frame);

  assert_eq!(air.view_distance_meters.to_bits(), 48.0_f64.to_bits());
  // (48 + 120) and 48 * 1.6 + 700, on a clear noon with no mist.
  assert_eq!(air.fog.near_meters.to_bits(), 168.0_f64.to_bits());
  assert_eq!(
    air.fog.far_meters.to_bits(),
    (48.0_f64 * 1.6 + 700.0).to_bits()
  );
}

#[test]
fn the_hour_decides_the_light_and_morning_brings_mist() {
  let world = meridian();
  let at = |hour: f64| clear_air(&world, &DayClock::at_hour(hour), &flying_over(376.0, 360.0));
  let (noon, midnight, misty) = (at(12.0), at(0.0), at(6.4));

  assert!(noon.air.sun_level > midnight.air.sun_level);
  assert!(noon.air.haze[2] > midnight.air.haze[2]);
  assert!(noon.daylight.light_direction[1] > 0.0 && midnight.daylight.light_direction[1] > 0.0);
  // At the mist's own hour the eye sees less far than at noon.
  assert!(misty.fog.far_meters < noon.fog.far_meters, "{misty:?}");
}

#[test]
fn above_the_sea_the_distance_fades_to_the_airs_haze_under_the_daylights_own_colour() {
  let world = meridian();
  let air = clear_air(
    &world,
    &DayClock::at_hour(12.0),
    &over_the_sea(30.0, 12.0, 0.0),
  );

  assert!(!air.under_sea);
  assert_eq!(air.haze_color, air.air.haze);
  assert_eq!(air.light_color, air.daylight.light_color);
}

#[test]
fn below_the_surface_the_view_is_the_seas_colour_light_and_sight() {
  let world = meridian();
  let clock = DayClock::at_hour(12.0);
  let air = clear_air(&world, &clock, &over_the_sea(-3.0, 12.0, 0.0));

  assert!(air.under_sea);
  assert_eq!(air.haze_color, underwater_color(air.air.dim));
  assert_eq!(air.light_color, sea_light(air.daylight.light_color));
  // Water takes the red out of the light.
  assert!(air.light_color[0] < air.daylight.light_color[0] * 0.5);
  // The free camera follows nothing: it sees the water's own sight and no further.
  assert_eq!(air.fog, underwater_haze(0.0));
  // The air itself is as it was: the water's surface still takes the sky's colour.
  assert_eq!(
    air.air,
    clear_air(&world, &clock, &over_the_sea(30.0, 12.0, 0.0)).air
  );

  // Behind an avatar the water hides what is further than its sight beyond the avatar.
  let mut followed = over_the_sea(-3.0, 12.0, 0.0);

  followed.follows = Some(Followed {
    x_tiles: OPEN_SEA.0,
    y_tiles: OPEN_SEA.1,
    altitude_meters: -4.0,
    distance_meters: 12.0,
    indoors: false,
  });
  assert_eq!(
    clear_air(&world, &clock, &followed).fog,
    underwater_haze(12.0)
  );
}

#[test]
fn the_surface_the_camera_is_under_is_the_one_the_tide_and_the_swell_have_moved() {
  let world = meridian();
  let (east, south) = (OPEN_SEA.0 * 10.0, OPEN_SEA.1 * 10.0);
  let under = |height: f64, hour: f64, seconds: f64| {
    clear_air(
      &world,
      &DayClock::at_hour(hour),
      &over_the_sea(height, hour, seconds),
    )
    .under_sea
  };

  // High water is at half past one in the afternoon and low water six hours before.
  for (hour, seconds) in [(13.5, 0.0), (7.5, 0.0), (13.5, 41.0), (19.5, 7.3)] {
    // The surface as it is drawn there and then: the camera is under what is seen.
    let rise = Sea::of(&world.manifest, seconds, tide_at(hour)).rise_at(east, south);

    // A hand's breadth under the surface as it stands there and then, and one over it.
    assert!(under(rise - 0.01, hour, seconds), "{hour} {seconds}");
    assert!(!under(rise + 0.01, hour, seconds), "{hour} {seconds}");
  }

  // Where the swell alone has the surface, with no tide: that height is under the sea at
  // high water and above it at low water.
  let manifest = &world.manifest;
  let (width, depth) = (
    f64::from(manifest.width_tiles) * manifest.tile_size_meters,
    f64::from(manifest.height_tiles) * manifest.tile_size_meters,
  );
  let swell_alone = sea_surface_at(east, south, 0.0, 0.0, width, depth);

  assert!(under(swell_alone, 13.5, 0.0) && !under(swell_alone, 7.5, 0.0));
}

#[test]
fn the_water_of_a_frame_has_its_tide_under_it_and_clear_weathers_surface() {
  let (high_water, low_water) = (
    FrameWater::unmarked(41.5, tide_at(13.5)),
    FrameWater::unmarked(41.5, tide_at(7.5)),
  );
  let clear = SurfaceState::under(0.0, rules::atmosphere::Conditions::CLEAR.wind);
  let (high, low) = (high_water.drawn(clear), low_water.drawn(clear));

  assert_eq!(high.seconds.to_bits(), 41.5_f64.to_bits());
  assert_eq!(high.tide_meters.to_bits(), tide_at(13.5).to_bits());
  assert_eq!(low.tide_meters.to_bits(), tide_at(7.5).to_bits());
  // 14 cm above mean sea level at high water and as far below it at low.
  assert!((high.tide_meters - 0.14).abs() < 1e-12 && (low.tide_meters + 0.14).abs() < 1e-12);
  // Under a clear sky no rain roughens it and no wind breaks it white.
  assert_eq!(high.surface.chop.to_bits(), 0.0_f64.to_bits());
  assert_eq!(high.surface.wave_strength.to_bits(), 0.2_f64.to_bits());
  assert_eq!(high.surface.sheen.to_bits(), 0.16_f64.to_bits());
  assert!(high.rings.is_empty() && high.bubbles.is_empty());
}
