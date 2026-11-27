//! Where the camera starts.

use game::{Options, USAGE, starting_camera};
use world::WorldSampler;

use super::meridian::meridian;
use super::places::highest_ground;

/// The options of a command line written as one string.
fn options(line: &str) -> Options {
  Options::from_arguments(line.split_whitespace().map(str::to_owned)).unwrap()
}

#[test]
fn the_camera_stands_the_asked_height_above_the_ground_at_the_asked_tile() {
  let world = &*meridian();
  let sampler = WorldSampler::new(world).unwrap();
  // The world's highest ground, well above the sea.
  let (x, y) = highest_ground();
  let tile = world.manifest.tile_size_meters;
  let camera = starting_camera(
    &options(&format!("--at {x},{y} --height 25 --yaw 90 --pitch -30")),
    world,
  )
  .unwrap();
  let ground = sampler.height_at(x, y) * tile;

  assert!(ground > 0.0);
  assert_eq!(camera.east_meters.to_bits(), (x * tile).to_bits());
  assert_eq!(camera.south_meters.to_bits(), (y * tile).to_bits());
  assert_eq!(camera.height_meters.to_bits(), (ground + 25.0).to_bits());
  assert_eq!(camera.yaw().to_bits(), 90.0_f64.to_radians().to_bits());
  assert_eq!(camera.pitch().to_bits(), (-30.0_f64).to_radians().to_bits());
}

#[test]
fn over_the_sea_the_height_is_measured_from_the_water_not_the_seabed() {
  let world = &*meridian();
  let sampler = WorldSampler::new(world).unwrap();
  let (mut x, mut y) = (0.0, 0.0);

  // The first tile centre found under water.
  'search: for row in 0..world.manifest.height_tiles {
    for column in 0..world.manifest.width_tiles {
      (x, y) = (f64::from(column) + 0.5, f64::from(row) + 0.5);

      if sampler.height_at(x, y) < -0.5 {
        break 'search;
      }
    }
  }

  let camera = starting_camera(&options(&format!("--at {x},{y} --height 12")), world).unwrap();

  assert!(sampler.height_at(x, y) < -0.5);
  assert_eq!(camera.height_meters.to_bits(), 12.0_f64.to_bits());
}

#[test]
fn with_no_place_asked_the_camera_starts_at_the_worlds_first_landmark() {
  let world = &*meridian();
  let landmark = &world.manifest.landmarks[0];
  let camera = starting_camera(&options(""), world).unwrap();

  let tile = world.manifest.tile_size_meters;

  assert_eq!(camera.east_meters.to_bits(), (landmark.x * tile).to_bits());
  assert_eq!(camera.south_meters.to_bits(), (landmark.y * tile).to_bits());
}

#[test]
fn with_no_bearing_or_tilt_asked_the_free_camera_looks_north_a_little_below_level() {
  let camera = starting_camera(&options(""), &meridian()).unwrap();

  assert_eq!(camera.yaw().to_bits(), 0.0_f64.to_bits());
  assert_eq!(camera.pitch().to_bits(), (-10.0_f64).to_radians().to_bits());
  // The defaults the help quotes are the ones the free camera uses.
  assert!(USAGE.contains("Default: 0 for the"));
  assert!(USAGE.contains("Default -10 for the free"));
}
