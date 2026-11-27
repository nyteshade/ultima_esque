//! The two walked routes that measure ground cover, and where a frame's grass grows round.

use std::path::Path;
use std::sync::Arc;

use game::{
  BenchFrame, BenchPilot, BenchRoute, FIXED_STEP_SECONDS, Followed, FrameWater, Land, LandOptions,
  grass_focus, land_solids,
};
use render::Camera;
use rules::grass::BLADE_HEIGHT;
use world::WorldSampler;

use super::meridian::meridian;
use super::places::{on_land, route_waypoints};
use super::walked_route::{WalkedRoute, reached_all, walked_tiles};

/// Running speed on open ground, in tiles a second: the fastest the avatar goes. Same
/// value as `RUN_SPEED` in avatar.js.
const RUN_SPEED: f64 = 3.0;

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// The tide at mean sea level, in meters above it.
const MEAN_TIDE: f64 = 0.0;

/// The run through the meadow with the camera low, and the same run from the window's
/// default view, from this crate's folder (`native/game`).
const MEADOW_ROUTES: [&str; 2] = [
  "../bench/routes/over-a-meadow-and-farmland.json",
  "../bench/routes/over-a-meadow-from-above.json",
];

/// A frame that follows an avatar at a place in tiles, `above` meters over the ground.
fn following(x_tiles: f64, y_tiles: f64, above: f64) -> BenchFrame {
  let world = meridian();
  let ground = WorldSampler::new(&world)
    .unwrap()
    .height_at(x_tiles, y_tiles)
    * 10.0;

  BenchFrame {
    camera: Camera::new(
      x_tiles * 10.0 - 30.0,
      ground + 20.0,
      y_tiles * 10.0,
      0.0,
      0.0,
    ),
    figure: None,
    follows: Some(Followed {
      x_tiles,
      y_tiles,
      altitude_meters: ground + above,
      distance_meters: 30.0,
      indoors: false,
    }),
    water: FrameWater::unmarked(0.0, MEAN_TIDE),
    gate: game::GateFrame::default(),
  }
}

#[test]
fn the_meadow_runs_reach_every_waypoint_through_grass_grain_and_scrub() {
  let world = meridian();
  // The walk the bench makes: stopped by what the bench draws.
  let land = Arc::new(Land::new(world.clone(), 1.0));

  for file in MEADOW_ROUTES {
    let route = BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap();
    let solids = land_solids(&world, Some(&land));
    let mut pilot = BenchPilot::new(route, world.clone(), solids, ASPECT, MEAN_TIDE).unwrap();
    let (mut frames, mut west, mut east) = (0, f64::INFINITY, f64::NEG_INFINITY);

    while let Some(frame) = pilot.next_frame().unwrap() {
      let at = frame.follows.unwrap().x_tiles;

      // Grass grows round the avatar all the way, and it is on its feet in it.
      let focus = grass_focus(&world, &LandOptions::default(), &frame)
        .unwrap()
        .unwrap();

      assert!((focus.east_meters - at * 10.0).abs() < 1e-9);
      assert!(focus.trodden, "{file}: off the ground at frame {frames}");
      west = west.min(at);
      east = east.max(at);
      frames += 1;
    }

    reached_all(&pilot.summary(), file);
    // From the meadow west of the field to the meadow east of it: every waypoint's
    // easting was passed, to within the half tile that counts as reaching it.
    let waypoints = route_waypoints(file);
    let (first, last) = (waypoints[0][0], waypoints[waypoints.len() - 1][0]);

    assert!(
      west < first.min(last) + 0.5 && east > first.max(last) - 0.5,
      "{file}: {west} to {east}"
    );

    // Over the grass of the meadow either side and through the standing grain of the
    // field between them, as the route's rule lays it (find-routes.mjs: farmland at the
    // middle, grass at either end).
    let walked = WalkedRoute::of(file);
    let (grass, grain) = (walked.share_on("grass"), walked.share_on("farmland"));

    assert_eq!(walked.summary, pilot.summary());
    assert_eq!(
      walked.first_and_last_terrain(),
      ("grass", "grass"),
      "{file}"
    );
    assert!(
      grass > 0.0 && grain > 0.0 && grass + grain > 0.9,
      "{file}: {grass} grass, {grain} grain"
    );
    // No faster than a run on open ground, and within the time the route allows.
    let BenchRoute::Walk(route) =
      BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
    else {
      panic!("{file} is a flight");
    };
    // The summary gives the length to a tenth of a tile, so it may be up to half a tenth
    // longer than the walk.
    let fewest = (walked_tiles(&pilot.summary()) - 0.05) / RUN_SPEED / FIXED_STEP_SECONDS;
    let most = route.most_seconds / FIXED_STEP_SECONDS;
    let frames = f64::from(u32::try_from(frames).unwrap());

    assert!(
      frames >= fewest && frames < most,
      "{file}: {frames} frames, from {fewest} to {most}"
    );
  }
}

#[test]
fn grass_grows_round_the_avatar_and_is_trodden_only_by_feet_among_the_blades() {
  let world = meridian();
  let land = LandOptions::default();
  let standing = grass_focus(&world, &land, &following(on_land().0, on_land().1, 0.0))
    .unwrap()
    .unwrap();

  assert_eq!(
    (standing.east_meters, standing.south_meters),
    (on_land().0 * 10.0, on_land().1 * 10.0)
  );
  assert!(standing.trodden);

  let brushing = following(on_land().0, on_land().1, BLADE_HEIGHT - 0.01);
  let flying = following(on_land().0, on_land().1, BLADE_HEIGHT + 0.01);

  assert!(
    grass_focus(&world, &land, &brushing)
      .unwrap()
      .unwrap()
      .trodden
  );
  assert!(
    !grass_focus(&world, &land, &flying)
      .unwrap()
      .unwrap()
      .trodden
  );
}

#[test]
fn grass_grows_round_the_free_camera_untrodden() {
  let world = meridian();
  let frame = BenchFrame {
    follows: None,
    ..following(on_land().0, on_land().1, 0.0)
  };
  let focus = grass_focus(&world, &LandOptions::default(), &frame)
    .unwrap()
    .unwrap();

  assert_eq!(
    (focus.east_meters, focus.south_meters),
    (frame.camera.east_meters, frame.camera.south_meters)
  );
  assert!(!focus.trodden);
}

#[test]
fn bare_ground_no_grass_and_a_model_alone_each_leave_the_grass_out() {
  let world = meridian();
  let frame = following(on_land().0, on_land().1, 0.0);
  let without = [
    LandOptions {
      bare: true,
      ..LandOptions::default()
    },
    LandOptions {
      no_grass: true,
      ..LandOptions::default()
    },
    LandOptions {
      model: Some("prop/broadleaf_a".to_owned()),
      ..LandOptions::default()
    },
  ];

  for land in without {
    assert_eq!(grass_focus(&world, &land, &frame).unwrap(), None);
  }
}
