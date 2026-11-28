//! Walking down into a dungeon from a cave mouth, and back out again: the avatar's own
//! player and the game's own rule for what E does.

use std::sync::Arc;
use std::time::Instant;

use game::{Land, Player, Use, land_solids};
use rules::Look;
use rules::avatar::AvatarInput;
use rules::interiors::dungeon::WALL_HEIGHT;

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
  let world = meridian();
  let (x, y) = {
    let landmark = &world.manifest.landmarks[cave()];

    (landmark.x, landmark.y)
  };
  let land = Arc::new(Land::new(Arc::clone(&world), 1.0));
  let solids = land_solids(&world, Some(&land));

  Player::new(world, solids, x, y, ASPECT, MEAN_TIDE).unwrap()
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
  let view = player
    .below_view(cave())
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
