//! Walking down into a dungeon from a cave mouth, and back out again: the avatar's own
//! player and the game's own rule for what E does.

use std::sync::Arc;
use std::time::Instant;

use game::{Land, Making, Player, Use, land_solids, level_model_name};
use rules::Look;
use rules::avatar::AvatarInput;
use rules::interiors::climate::climate_around;
use rules::interiors::dungeon::WALL_HEIGHT;
use rules::interiors::{PlaceKey, entry_for};

use super::meridian::meridian;

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// One frame at 120 a second.
const FRAME: f64 = 1.0 / 120.0;

/// The tide at mean sea level, in meters above it: these walks are on land.
const MEAN_TIDE: f64 = 0.0;

/// The name of the cave the tests go down into: the one the handover names.
const CAVE: &str = "Harden Cave";

/// The landmark of that name, as its place in the manifest's list.
fn cave() -> usize {
  meridian()
    .manifest
    .landmarks
    .iter()
    .position(|landmark| landmark.name == CAVE)
    .expect("the world has Harden Cave")
}

/// A player standing at the mouth of the cave, on the ground there.
fn at_the_mouth() -> Player {
  at_the_mouth_with_land().0
}

/// The same player and the land it is drawn from, whose book holds the models that have
/// been built.
fn at_the_mouth_with_land() -> (Player, Arc<Land>) {
  let world = meridian();
  let (x, y) = {
    let landmark = &world.manifest.landmarks[cave()];

    (landmark.x, landmark.y)
  };
  let land = Arc::new(Land::new(Arc::clone(&world), 1.0));
  let solids = land_solids(&world, Some(&land));
  let player = Player::new(world, solids, x, y, ASPECT, MEAN_TIDE).unwrap();

  (player, land)
}

/// The name the land's book keeps the cave's first level under, worked out the way
/// `below_landmark_by` works it out: the level is in the book once somebody has built it.
fn cave_level_name() -> String {
  let world = meridian();
  let landmark = &world.manifest.landmarks[cave()];
  let sampler = world::WorldSampler::new(&world).unwrap();
  let climate = climate_around(&world.manifest, &sampler, landmark.x, landmark.y).unwrap();
  let Some(PlaceKey::Dungeon { style, seed, level }) =
    entry_for(&landmark.model, landmark.x, landmark.y, climate)
  else {
    panic!("{CAVE} has no dungeon under it");
  };

  level_model_name(style, seed, level)
}

/// Holding forward at a walk.
fn forward() -> AvatarInput {
  AvatarInput {
    intent_y: 1.0,
    ..AvatarInput::default()
  }
}

#[test]
fn standing_at_a_cave_mouth_e_goes_down_into_the_first_level_and_the_avatar_stands_on_its_floor() {
  let mut player = at_the_mouth();

  assert_eq!(player.mouth_at(), Some(cave()));
  assert_eq!(player.use_at(None), Use::Enter);

  let began = Instant::now();
  // The build ask, the way the window's worker thread makes it: `Player::below_view` on
  // its own takes what is built and builds nothing, so this test asks for the level with
  // `Making::Build` to time a build at all.
  let view = player
    .below_view_by(cave(), Making::Build)
    .unwrap()
    .expect("a level under it");

  player.enter_below_with(view, cave());

  let took = began.elapsed().as_secs_f64() * 1000.0;
  let below = player.below().expect("down in the level");

  println!("entering {CAVE} took {took:.1} ms");
  // A level is built in a few tens of milliseconds, which is more than a frame has: the
  // window builds it on a worker thread and waits a frame or two at the mouth.
  // Measured on this machine: 30 ms in a release build, 0.3-0.7 s in a debug one, and up
  // to 2.3 s in a debug build with the whole workspace's tests running at once. The bound
  // is only there to catch a hang: the number is what the report needs.
  assert!(took < 30_000.0, "entering took {took} ms");
  // The avatar stands on the level's floor, at the way in.
  let [x, y, z] = below.at();
  let [wx, _, wz] = below.view.life.way_in();

  assert!((y - below.floor()).abs() < 1e-9);
  assert!((x - wx).abs() < 1e-9 && (z - wz).abs() < 1e-9);
  // The floor is the ground at the mouth, less the depth the level lies at.
  let ground = {
    let world = meridian();
    let sampler = world::WorldSampler::new(&world).unwrap();
    let landmark = &world.manifest.landmarks[cave()];

    sampler.height_at(landmark.x, landmark.y) * world.manifest.tile_size_meters
  };

  assert!(
    y < ground - 50.0,
    "the level is at {y}, the ground at {ground}"
  );
  // The camera is inside the level: above its floor and under its roof.
  let camera = player.camera();

  assert!(camera.height_meters > below.floor());
  assert!(camera.height_meters < below.floor() + WALL_HEIGHT);
  // And the avatar is under a roof of rock, where no rain falls.
  assert!(player.followed().indoors);
  // E at the way in comes back out.
  assert_eq!(player.use_at(None), Use::Leave);
}

#[test]
fn asking_at_a_cave_mouth_takes_a_built_level_and_never_builds_one() {
  let (player, land) = at_the_mouth_with_land();
  let name = cave_level_name();

  assert!(
    land.book().extra_built(&name).is_none(),
    "the cave's level was built before anyone asked for it"
  );
  // The window's own ask, made on the thread that draws: a level that is not built yet
  // gives nothing, and nothing is built by the asking. The window hands the job to a
  // worker thread instead (`Pending::start`).
  assert!(
    player.below_view(cave()).unwrap().is_none(),
    "below_view answered with a level that was not built yet"
  );
  assert!(
    land.book().extra_built(&name).is_none(),
    "below_view built the level's model on the thread that asked"
  );
  // The worker's ask builds it.
  let view = player
    .below_view_by(cave(), Making::Build)
    .unwrap()
    .expect("a level under it");

  assert!(
    land.book().extra_built(&name).is_some(),
    "the build ask left nothing in the book"
  );
  // A second visit takes the built level at once, from the same model.
  let again = player.below_view(cave()).unwrap().expect("the built level");

  assert_eq!(again.model.0, view.model.0);
}

#[test]
fn a_level_laid_out_once_is_kept_and_the_ask_that_draws_lays_nothing_out() {
  let (player, land) = at_the_mouth_with_land();

  assert_eq!(
    land.dungeons().layouts(),
    0,
    "a level was laid out before anyone asked for one"
  );
  // The worker's ask lays the level out and keeps it.
  let built = player
    .below_view_by(cave(), Making::Build)
    .unwrap()
    .expect("a level under it");

  assert_eq!(land.dungeons().layouts(), 1, "the build ask laid it out");
  // The window's own ask, on the thread that draws: it reads what is kept, and lays
  // nothing out.
  let kept = player.below_view(cave()).unwrap().expect("the kept level");

  assert_eq!(
    land.dungeons().layouts(),
    1,
    "the ask that draws laid the level out again"
  );
  assert_eq!(kept.model.0, built.model.0, "a different model came back");
  assert_eq!(
    *kept.life.level(),
    *built.life.level(),
    "a different level came back"
  );
}

#[test]
fn two_build_asks_in_a_row_lay_the_level_out_once() {
  let (player, land) = at_the_mouth_with_land();
  let first = player
    .below_view_by(cave(), Making::Build)
    .unwrap()
    .expect("a level under it");
  let second = player
    .below_view_by(cave(), Making::Build)
    .unwrap()
    .expect("a level under it");

  assert_eq!(
    land.dungeons().layouts(),
    1,
    "the second build ask laid the level out again"
  );
  // The same level, not a copy of it: one layout serves every ask.
  assert!(
    std::ptr::eq(first.life.level(), second.life.level()),
    "the two asks were given two levels"
  );
}

#[test]
fn the_vermin_are_made_fresh_on_each_ask_though_the_level_is_kept() {
  let (player, land) = at_the_mouth_with_land();
  let mut first = player
    .below_view_by(cave(), Making::Build)
    .unwrap()
    .expect("a level under it");
  let mut draws = || 0.5;
  // Where the vermin start, before any frame has moved them.
  let mut at_first = Vec::new();

  first.life.step(0.0, &mut draws, &mut at_first);
  // A while down in the level: the bats have circled and the rats have run.
  for _ in 0..120 {
    let mut living = Vec::new();

    first.life.step(FRAME, &mut draws, &mut living);
  }

  // A second visit, from what is kept: its vermin start where the level's seed puts
  // them, not where the first visit left them.
  let mut second = player.below_view(cave()).unwrap().expect("the kept level");
  let mut at_second = Vec::new();

  second.life.step(0.0, &mut draws, &mut at_second);

  assert_eq!(
    at_second, at_first,
    "the second visit's vermin carried on from the first visit's"
  );
  assert!(
    std::ptr::eq(first.life.level(), second.life.level()),
    "the second visit was given a level of its own"
  );
  assert_eq!(land.dungeons().layouts(), 1, "the second visit laid it out");
}

#[test]
fn walking_into_a_dungeon_wall_stops_the_avatar() {
  let mut player = at_the_mouth();

  player.enter_below(cave()).unwrap();

  let floor = player.below().unwrap().floor();
  let mut walked = 0.0;

  // Walk for four seconds: a level's rooms are a few cells across, so the avatar meets
  // rock or something lying about long before it has gone that far.
  for _ in 0..480 {
    let before = player
      .below()
      .unwrap()
      .walk
      .x
      .hypot(player.below().unwrap().walk.z);

    player.step(FRAME, &forward(), &Look::default()).unwrap();

    let below = player.below().unwrap();
    let after = below.walk.x.hypot(below.walk.z);

    // Never in the rock, and never off the floor.
    assert!(!below.level().blocked(below.walk.x, below.walk.z));
    assert!((below.at()[1] - floor).abs() < 1e-9);
    walked += (after - before).abs();
  }

  let below = player.below().unwrap();
  let stopped_at = (below.walk.x, below.walk.z);

  // It has come up against something: a step further is refused.
  let blocked = below.level().blocked(stopped_at.0, stopped_at.1);

  assert!(
    !blocked,
    "the avatar ended inside the rock at {stopped_at:?}"
  );
  // It moved, and it is still on the level.
  assert!(walked > 0.0);
  assert!(below.walk.x.abs() < 60.0 && below.walk.z.abs() < 60.0);
}

#[test]
fn e_at_the_way_in_leaves_and_the_avatar_stands_outside_on_the_ground() {
  let mut player = at_the_mouth();
  let outside = (player.avatar().x, player.avatar().y);

  player.enter_below(cave()).unwrap();
  assert!(player.below().is_some());
  assert_eq!(player.use_at(None), Use::Leave);

  player.leave_below();

  assert!(player.below().is_none());
  // Back outside the mouth, on the ground, and not on the spot that would take it
  // straight back in.
  let landmark = &meridian().manifest.landmarks[cave()];
  let tile = meridian().manifest.tile_size_meters;
  let away = (player.avatar().x - landmark.x).hypot(player.avatar().y - landmark.y) * tile;

  assert!(away > 0.0, "still on the mouth's own spot");
  assert!(
    (player.avatar().x - outside.0).hypot(player.avatar().y - outside.1) * tile < 2.0,
    "put down far from where it went down"
  );
  let world = meridian();
  let sampler = world::WorldSampler::new(&world).unwrap();
  let ground = sampler.height_at(player.avatar().x, player.avatar().y) * tile;

  assert!(
    (player.avatar().altitude - ground).abs() < 1e-6,
    "feet at {} on ground at {ground}",
    player.avatar().altitude
  );
  assert!(!player.avatar().flying && !player.avatar().swimming);
  // Facing away from the mouth.
  let to_mouth = (landmark.x - player.avatar().x).atan2(landmark.y - player.avatar().y);

  assert!(
    (player.avatar().heading - to_mouth).abs() > 2.0,
    "facing the mouth again"
  );
}

#[test]
fn a_person_nearer_than_the_cave_mouth_is_spoken_to_and_the_mouth_is_not_used() {
  let world = meridian();
  let tile = world.manifest.tile_size_meters;
  let (x, y) = {
    let landmark = &world.manifest.landmarks[cave()];

    // Two meters south of the mouth's middle, still at its mouth.
    (landmark.x, landmark.y + 2.0 / tile)
  };
  let land = Arc::new(Land::new(Arc::clone(&world), 1.0));
  let solids = land_solids(&world, Some(&land));
  let player = Player::new(world, solids, x, y, ASPECT, MEAN_TIDE).unwrap();

  assert_eq!(player.mouth_at(), Some(cave()));
  // Someone a meter off: nearer than the mouth, so they are spoken to.
  assert_eq!(player.use_at(Some(1.0)), Use::Elsewhere);
  // Someone further off than the mouth: the mouth is used.
  assert_eq!(player.use_at(Some(50.0)), Use::Enter);
  // Nobody near: the mouth is used.
  assert_eq!(player.use_at(None), Use::Enter);
}
