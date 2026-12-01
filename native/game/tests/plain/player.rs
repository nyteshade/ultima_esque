//! The player: the avatar, its pose and its camera, one frame at a time, over Meridian.

use std::sync::Arc;

use game::{
  Land, Obstacles, Options, Player, ViewKind, find_open_spot, land_solids, pose_for_picture,
  start_player, starting_place,
};
use rules::avatar::AvatarInput;
use rules::water_surface::Sea;
use rules::{Collision, Look};
use world::WorldSampler;

use super::meridian::meridian;
use super::places::{at_sea, chunk_meters, forest_chunk, on_land, shut_ground, tile_meters};

/// A command line set down on level open country, with `more` asked after it.
fn ashore(more: &str) -> Options {
  let (x, y) = on_land();

  options(&format!("--view third --at {x},{y}{more}"))
}

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// The tide at mean sea level, in meters above it: these walks are on land.
const MEAN_TIDE: f64 = 0.0;

/// One frame at 120 a second.
const FRAME: f64 = 1.0 / 120.0;

/// How far a length may be from what double-precision arithmetic of a few steps gives.
const TOLERANCE: f64 = 1e-9;

/// How far aside Ctrl brings the avatar down, at most, in meters (`LANDING_RINGS` rings of
/// `LANDING_RING` in `player/landing.rs`).
const LANDING_REACH_METERS: f64 = 8.0;

/// How far south of the first landmark's footprint the avatar is set down, in tiles. Same
/// value as `BESIDE_HOME` in `src/player/starting_place.rs`.
const TILES_BESIDE_HOME: f64 = 1.0;

/// How far from a point `find_open_spot` looks for an open one, in tiles: its 40 rings of
/// half a tile, the outermost being the 39th.
const OPEN_SPOT_REACH_TILES: f64 = 20.0;

/// How many times as fast a run is as a walk. Same value as `RUN_SPEED / WALK_SPEED` in
/// avatar.js (3 and 0.5 tiles a second).
const RUN_OVER_WALK: f64 = 6.0;

/// The most a slope down speeds a walker or a runner, as a share of level speed. Same
/// value as the `1.15` of `Math.min(1.15, …)` in avatar.js.
const FASTEST_GRADE: f64 = 1.15;

/// The options of a command line written as one string.
fn options(line: &str) -> Options {
  Options::from_arguments(line.split_whitespace().map(str::to_owned)).unwrap()
}

/// Holding forward, walking or running.
fn forward(running: bool) -> AvatarInput {
  AvatarInput {
    intent_y: 1.0,
    running,
    ..AvatarInput::default()
  }
}

#[test]
fn the_avatar_starts_on_open_ground_just_south_of_the_first_landmark() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let collision = Collision::new(&world, &sampler).unwrap();
  let obstacles = Obstacles::new(&world, &sampler, None).unwrap();
  let home = &world.manifest.landmarks[0];
  let (x, y) = starting_place(&world, None).unwrap();

  assert!(!obstacles.blocked(&sampler, x, y).unwrap());
  // The browser version's rule, from the landmark's own record: the open spot nearest the
  // point one tile south of the footprint of the world's first landmark.
  let beside = (
    home.x,
    home.y + home.footprint_tiles / 2.0 + TILES_BESIDE_HOME,
  );

  assert_eq!(
    (x, y),
    find_open_spot(&obstacles, &sampler, beside.0, beside.1).unwrap()
  );
  // South of the landmark's middle, and no further from the point than the search goes.
  assert!(y > home.y, "{y} is not south of {}", home.y);
  assert!((x - beside.0).hypot(y - beside.1) <= OPEN_SPOT_REACH_TILES);
  // The browser's rules shut a circle round a landmark it draws as a miniature (a shrine,
  // a standing stone). Here a place is shut by what is drawn on it: on bare ground such a
  // landmark's own place is open wherever its ground is, and a search from it need not
  // step outward. The world's first such landmark on open ground is taken.
  let ringed = world
    .manifest
    .landmarks
    .iter()
    .find(|landmark| {
      landmark.collision_radius_tiles > 0.0 && sampler.blocked_at(landmark.x, landmark.y) < 0.5
    })
    .expect("a landmark with a circle of its own, on open ground");

  assert!(collision.blocked(&sampler, ringed.x, ringed.y));
  assert!(!obstacles.blocked(&sampler, ringed.x, ringed.y).unwrap());
  assert_eq!(
    find_open_spot(&obstacles, &sampler, ringed.x, ringed.y).unwrap(),
    (ringed.x, ringed.y)
  );

  // From ground that is shut (a mountain's), the search steps outward until it is open.
  let shut = shut_ground();

  assert!(sampler.blocked_at(shut.0, shut.1) >= 0.9);
  let (out_x, out_y) = find_open_spot(&obstacles, &sampler, shut.0, shut.1).unwrap();

  assert!(obstacles.blocked(&sampler, shut.0, shut.1).unwrap());
  assert!(!obstacles.blocked(&sampler, out_x, out_y).unwrap());
  assert!((out_x - shut.0).hypot(out_y - shut.1) <= 20.0);
}

#[test]
fn a_new_player_stands_on_the_ground_with_the_camera_behind_and_above() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let (x, y) = on_land();
  let (east, south) = (x * tile_meters(), y * tile_meters());
  let player = Player::new(world.clone(), None, x, y, ASPECT, MEAN_TIDE).unwrap();
  let ground = sampler.height_at(x, y) * tile_meters();
  let figure = player.figure().unwrap();
  let camera = player.camera();

  assert_eq!(figure.height_meters.to_bits(), ground.to_bits());
  assert_eq!(figure.east_meters.to_bits(), east.to_bits());
  assert_eq!(figure.south_meters.to_bits(), south.to_bits());
  // The starting zoom is the middle preset, 11 tiles across this picture.
  assert!(
    (player.rig().distance() - 30.0).abs() < TOLERANCE,
    "it glides there from 30 m"
  );
  assert!(
    (player.rig().view_width_tiles() - 30.0 * 2.0 * 22.5_f64.to_radians().tan() * ASPECT / 10.0)
      .abs()
      < TOLERANCE
  );
  // The camera stands at the rig's angle: south and a little east of the avatar, above
  // it, looking back down at its eyes.
  assert!(camera.south_meters > south && camera.east_meters > east);
  assert!(camera.height_meters > ground + 1.5 && camera.pitch() < 0.0);
}

#[test]
fn holding_forward_walks_away_from_the_camera_and_shift_runs_several_times_as_fast() {
  let world = meridian();
  let (x, y) = on_land();
  let mut walker = Player::new(world.clone(), None, x, y, ASPECT, MEAN_TIDE).unwrap();
  let mut runner = walker.clone();
  let yaw = walker.rig().yaw();

  for _ in 0..120 {
    walker
      .step(FRAME, &forward(false), &Look::default())
      .unwrap();
    runner
      .step(FRAME, &forward(true), &Look::default())
      .unwrap();
  }

  let (dx, dy) = (walker.avatar().x - x, walker.avatar().y - y);
  let walked = dx.hypot(dy);
  let ran = (runner.avatar().x - x).hypot(runner.avatar().y - y);

  // Forward is away from the camera: `(-sin(yaw), -cos(yaw))`.
  assert!((dx / walked + yaw.sin()).abs() < 1e-6 && (dy / walked + yaw.cos()).abs() < 1e-6);
  assert!(
    walked > 0.2 && walked < 0.6,
    "a second's walk covered {walked} tiles"
  );
  // Six times as fast over the same ground; the runner gets further, onto other ground
  // and a gentle slope, which may slow it more or speed it a little (no more than the
  // most a slope down speeds anyone).
  assert!(
    ran / walked > 3.5 && ran / walked <= RUN_OVER_WALK * FASTEST_GRADE,
    "a run is {} times a walk",
    ran / walked
  );
  assert!(walker.avatar().speed > 0.0);
  // The figure faces the way it goes and its legs have moved.
  assert!((walker.avatar().heading.sin() - dx / walked).abs() < 1e-3);
  assert!(walker.figure().unwrap().pose.legs[0][0].abs() > 0.01);
}

#[test]
fn through_its_eyes_the_avatar_is_not_drawn_and_the_camera_is_at_its_eyes() {
  let (x, y) = on_land();
  let mut player = Player::new(meridian(), None, x, y, ASPECT, MEAN_TIDE).unwrap();

  player.rig_mut().toggle_first_person();
  player
    .step(FRAME, &AvatarInput::default(), &Look::default())
    .unwrap();

  let camera = player.camera();

  assert!(player.figure().is_none());
  assert!((camera.east_meters - x * tile_meters()).abs() < TOLERANCE);
  assert!((camera.height_meters - (player.avatar().altitude + 1.5)).abs() < TOLERANCE);
  assert!(
    camera.pitch().abs() < TOLERANCE,
    "the first-person view starts level"
  );

  player.rig_mut().toggle_first_person();
  assert!(player.figure().is_some());
}

#[test]
fn taking_off_lifts_the_avatar_and_landing_is_refused_where_it_could_not_stand_or_step_aside() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  // Ground the walk grid shuts: a mountain's.
  let shut = shut_ground();

  assert!(sampler.blocked_at(shut.0, shut.1) >= 0.9);
  let mut player = Player::new(world.clone(), None, shut.0, shut.1, ASPECT, MEAN_TIDE).unwrap();

  player.take_off();

  for _ in 0..360 {
    player
      .step(FRAME, &AvatarInput::default(), &Look::default())
      .unwrap();
  }

  assert!(player.avatar().flying);
  assert!(
    player.avatar().altitude > 25.0,
    "three seconds up: {}",
    player.avatar().altitude
  );

  player.land().unwrap();
  assert!(player.avatar().flying, "a mountain cannot be landed on");
  assert_eq!(player.avatar().notice.text(), "can't land here");

  // Nor can the top of a tree: over the middle of a trunk the avatar comes down beside it,
  // on the nearest open ground within 8 m. On bare ground, where no tree is drawn, it
  // lands on the same spot.
  let land = Arc::new(Land::new(world.clone(), 1.0));
  let solids = land_solids(&world, Some(&land)).unwrap();
  // The first outline of the chunk the shipped forest run begins in: a trunk.
  let chunk = forest_chunk();
  let trunk = solids.chunk(chunk, chunk).unwrap().unwrap().outlines()[0].collider;
  let (x, y) = (
    (f64::from(chunk.cx) * chunk_meters() + trunk.x) / tile_meters(),
    (f64::from(chunk.cy) * chunk_meters() + trunk.z) / tile_meters(),
  );

  for (solids, aside) in [(Some(solids), true), (None, false)] {
    let mut player = Player::new(world.clone(), solids, x, y, ASPECT, MEAN_TIDE).unwrap();

    player.take_off();
    player.land().unwrap();
    assert!(!player.avatar().flying, "landed, aside {aside}");
    let moved = (player.avatar().x - x).hypot(player.avatar().y - y) * tile_meters();

    if aside {
      assert!(
        moved > 0.0 && moved <= LANDING_REACH_METERS + TOLERANCE,
        "came down {moved} m from the trunk"
      );
    } else {
      assert!(moved < TOLERANCE, "came down {moved} m from where it was");
    }
  }
}

#[test]
fn the_command_line_puts_the_camera_where_it_asks() {
  let world = meridian();
  let asked = ashore(" --yaw 90 --pitch -20 --zoom 2");
  let player = start_player(&asked, &world, None, ASPECT).unwrap();
  let camera = player.camera();
  let (x, _) = on_land();

  // Looking east and down from 20 degrees above: the camera is west of the avatar.
  assert!(camera.east_meters < x * tile_meters());
  assert!(
    (camera.yaw() - 90.0_f64.to_radians()).abs() < 1e-6,
    "{}",
    camera.yaw()
  );
  assert!((player.avatar().x - x).abs() < TOLERANCE);
  assert!(player.figure().is_some());

  let first = start_player(&options("--view first --yaw 180"), &world, None, ASPECT).unwrap();

  assert!(first.figure().is_none());
  assert!((first.camera().yaw().abs() - 180.0_f64.to_radians()).abs() < 1e-6);
  assert_eq!(options("--view first").view, Some(ViewKind::First));
}

#[test]
fn a_picture_first_lets_the_avatar_stand_then_walks_it_and_the_same_options_give_the_same_frame() {
  let world = meridian();
  let asked = ashore(" --yaw 0 --zoom 2 --walk 1.5 --run");
  let (x, y) = on_land();
  let pose = |asked: &Options| {
    let mut player = start_player(asked, &world, None, ASPECT).unwrap();

    pose_for_picture(&mut player, asked).unwrap();

    player
  };
  let (first, second) = (pose(&asked), pose(&asked));
  let still = pose(&ashore(" --yaw 0 --zoom 2"));

  assert_eq!(first.avatar(), second.avatar());
  assert_eq!(first.camera(), second.camera());
  // A bearing of 0 is north: a second and a half of running covers some tiles of it.
  assert!(first.avatar().y < y - 2.0 && (first.avatar().x - x).abs() < 0.2);
  assert!(first.avatar().speed > 1.0);
  assert_eq!(still.avatar().speed.to_bits(), 0.0_f64.to_bits());
  assert!((still.avatar().x - x).abs() < TOLERANCE);
  // The zoom has closed on what was asked: two tiles across.
  assert!((still.rig().view_width_tiles() - 2.0).abs() < 1e-3);
}

#[test]
fn set_down_in_the_sea_the_avatar_floats_and_set_to_fly_it_hovers() {
  let world = meridian();
  let (sea_x, sea_y) = at_sea();
  let (land_x, land_y) = on_land();
  let afloat = {
    let asked = options(&format!("--view third --at {sea_x},{sea_y}"));
    let mut player = start_player(&asked, &world, None, ASPECT).unwrap();

    pose_for_picture(&mut player, &asked).unwrap();

    player
  };
  let aloft = {
    let asked = options(&format!("--view third --at {land_x},{land_y} --flying"));
    let mut player = start_player(&asked, &world, None, ASPECT).unwrap();

    pose_for_picture(&mut player, &asked).unwrap();

    player
  };

  let water = afloat.water();
  let tile = world.manifest.tile_size_meters;
  let surface =
    Sea::of(&world.manifest, water.seconds, water.tide_meters).rise_at(sea_x * tile, sea_y * tile);

  assert!(afloat.avatar().swimming);
  // A swimmer's feet are 0.55 m under the surface, where the tide of the hour and the
  // swell of the moment have carried it: it has ridden the water for two seconds.
  assert!(
    (afloat.avatar().altitude - (surface - 0.55)).abs() < 1e-6,
    "{} under a surface at {surface}",
    afloat.avatar().altitude
  );
  assert!(aloft.avatar().flying && aloft.avatar().altitude > 25.0);
}

#[test]
fn swinging_the_camera_round_moves_only_the_camera() {
  let world = meridian();
  let asked = ashore(" --yaw 0 --zoom 1 --walk 1 --orbit 90");
  let mut plain =
    start_player(&ashore(" --yaw 0 --zoom 1 --walk 1"), &world, None, ASPECT).unwrap();
  let mut swung = start_player(&asked, &world, None, ASPECT).unwrap();

  pose_for_picture(&mut plain, &ashore(" --yaw 0 --zoom 1 --walk 1")).unwrap();
  pose_for_picture(&mut swung, &asked).unwrap();

  assert_eq!(plain.avatar(), swung.avatar());
  assert_eq!(plain.figure(), swung.figure());
  // Behind a walker going north the camera looks north; swung a quarter turn clockwise
  // seen from above it stands to the walker's west and looks east, at its left side.
  assert!((plain.camera().yaw()).abs() < 1e-6);
  assert!(
    (swung.camera().yaw() - 90.0_f64.to_radians()).abs() < 1e-6,
    "{}",
    swung.camera().yaw()
  );
  assert!(swung.camera().east_meters < swung.avatar().x * tile_meters());
}
