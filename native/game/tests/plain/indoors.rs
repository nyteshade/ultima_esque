//! Buildings walked into: doors that open, floors stood on, walls that stop, and the
//! camera kept in the room.

use std::sync::{Arc, LazyLock};

use game::{DoorSwings, Land, MoverKey, NearDoor, Player, Standing, Subject, Walker, land_solids};
use models::{BuildingKind, BuildingPlan, Collider, Vec3};
use rules::Look;
use rules::avatar::AvatarInput;

use crate::meridian::meridian;

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// One frame at 120 a second.
const FRAME: f64 = 1.0 / 120.0;

/// Side of one of Meridian's tiles, in meters.
const TILE: f64 = 10.0;

/// Meridian's land, with its models built once for every test here.
static LAND: LazyLock<Arc<Land>> = LazyLock::new(|| Arc::new(Land::new(meridian(), 1.0)));

/// Holding forward at a walk.
fn forward() -> AvatarInput {
  AvatarInput {
    intent_y: 1.0,
    ..AvatarInput::default()
  }
}

/// The first building of a kind among the world's landmarks, looked up from the land:
/// its plan and where it stands.
fn first(kind: BuildingKind) -> (Arc<BuildingPlan>, Standing) {
  (0..meridian().manifest.landmarks.len())
    .filter_map(|index| LAND.site(index).ok())
    .find_map(|site| {
      site
        .standings
        .iter()
        .find_map(|stood| match &stood.subject {
          Subject::Building { plan, .. } if plan.kind == kind => {
            Some((Arc::clone(plan), stood.clone()))
          }
          _ => None,
        })
    })
    .expect("the world has such a building")
}

/// A place in a building's own space as meters east and south on the map.
fn on_the_map(stood: &Standing, x: f64, z: f64) -> (f64, f64) {
  let turned = Vec3::new(x, 0.0, z).turned_y(stood.turn);

  (stood.x + turned.x, stood.z + turned.z)
}

/// A place on the map, in meters, in a building's own space.
fn in_the_building(stood: &Standing, east: f64, south: f64) -> Vec3 {
  Vec3::new(east - stood.x, 0.0, south - stood.z).turned_y(-stood.turn)
}

/// A player set down at a place, in meters, with forward toward another.
fn walker_toward(from: (f64, f64), to: (f64, f64)) -> Player {
  let solids = land_solids(&meridian(), Some(&LAND));
  let mut player = Player::new(
    meridian(),
    solids,
    from.0 / TILE,
    from.1 / TILE,
    ASPECT,
    0.0,
  )
  .unwrap();
  let pitch = player.rig().pitch();

  player
    .rig_mut()
    .turn_to((from.0 - to.0).atan2(from.1 - to.1), pitch);
  player
    .step(0.0, &AvatarInput::default(), &Look::default())
    .unwrap();

  player
}

#[test]
fn a_door_swings_open_for_an_avatar_that_comes_up_to_it_and_stops_it_until_it_has() {
  let key = MoverKey {
    landmark: 0,
    standing: 0,
    part: 0,
  };
  // A leaf 1 m wide, 5 cm thick and 2 m tall, shut across a doorway at the origin.
  let doors = [NearDoor {
    key,
    leaf: Collider::rect(0.0, 0.0, 0.5, 0.025, 2.0),
  }];
  let mut swings = DoorSwings::default();
  let avatar = Walker::AVATAR;
  let stopped = |swings: &DoorSwings| {
    swings
      .shut_in_the_way(&doors, 0.0, 0.1, 0.0, &avatar)
      .is_some()
  };

  // Far off it stays shut, and shut it stops whoever stands in the doorway.
  swings.step(1.0, &doors, 0.0, 10.0, 0.0);
  assert_eq!(swings.open(&doors), vec![(key, 0.0)]);
  assert!(stopped(&swings));

  // Come up to within 3 m it swings: gently at first, open in 0.4 s.
  swings.step(0.1, &doors, 0.0, 2.5, 0.0);

  let early = swings.open(&doors)[0].1;

  assert!(
    early > 0.0 && early < 0.25,
    "a quarter of the time in: {early}"
  );
  assert!(stopped(&swings), "a leaf barely moved is still in the way");
  swings.step(0.3, &doors, 0.0, 1.0, 0.0);
  assert!((swings.open(&doors)[0].1 - 1.0).abs() < 1e-9);
  assert!(!stopped(&swings));

  // On the floor above, nobody is at this door.
  swings.step(0.4, &doors, 0.0, 1.0, 3.0);
  assert_eq!(swings.open(&doors), vec![(key, 0.0)]);
}

#[test]
fn walked_at_its_door_the_avatar_goes_into_a_building_onto_its_floor_with_the_camera_in_the_room() {
  let mut entered = 0;

  for kind in [
    BuildingKind::Chapel,
    BuildingKind::GreatHall,
    BuildingKind::CommonHall,
  ] {
    let (plan, stood) = first(kind);
    let opening = plan.entrances().next().expect("a way in");
    let frame = plan.opening_frame(opening).unwrap();
    let floor = stood.y + plan.floor_level(0);
    let (west, east, north, south) = plan.interior(0);
    // From 6 m outside the door, square to it, toward a point 3 m inside.
    let outside = frame.origin + frame.z * 6.0;
    let within = frame.origin - frame.z * 3.0;
    let mut player = walker_toward(
      on_the_map(&stood, outside.x, outside.z),
      on_the_map(&stood, within.x, within.z),
    );
    let mut opened: f64 = 0.0;

    for _ in 0..360 {
      player.step(FRAME, &forward(), &Look::default()).unwrap();
      opened = player
        .doors_open()
        .iter()
        .map(|(_, share)| *share)
        .fold(opened, f64::max);
    }

    let avatar = player.avatar();
    let at = in_the_building(&stood, avatar.x * TILE, avatar.y * TILE);
    let camera = player.camera();
    let seen_from = in_the_building(&stood, camera.east_meters, camera.south_meters);
    let inside = |point: Vec3, spare: f64| {
      point.x > west + spare
        && point.x < east - spare
        && point.z > north + spare
        && point.z < south - spare
    };

    assert!(
      (opened - 1.0).abs() < 1e-9,
      "{kind:?}: its door opened {opened}"
    );
    assert!(
      inside(at, 0.0),
      "{kind:?}: the avatar ended at {at:?}, outside its walls"
    );
    assert!(
      (avatar.altitude - floor).abs() < 0.02,
      "{kind:?}: feet at {} on a floor at {floor}",
      avatar.altitude
    );
    // The camera is in the room with it: half a meter clear of the walls, under the
    // ceiling, and not below the floor.
    assert!(
      inside(seen_from, 0.5),
      "{kind:?}: the camera is at {seen_from:?}"
    );
    assert!(
      camera.height_meters > floor && camera.height_meters < floor + plan.headroom(0) - 0.5,
      "{kind:?}: the camera is {} m up in a room from {floor} to {}",
      camera.height_meters,
      floor + plan.headroom(0)
    );
    // Under the roof, where the weather lets no rain fall round the camera.
    assert!(player.followed().indoors, "{kind:?}: not taken as indoors");
    entered += 1;
  }

  assert_eq!(entered, 3);
}

#[test]
fn walked_at_a_wall_the_avatar_stays_outside_it() {
  let (plan, stood) = first(BuildingKind::Chapel);
  let door = plan
    .opening_frame(plan.entrances().next().unwrap())
    .unwrap();
  // From 6 m beyond the wall opposite the door, toward the middle of the building.
  let outside = Vec3::new(0.0, 0.0, 0.0) - door.z * (plan.footprint.half_extent().1 + 6.0);
  let mut player = walker_toward(
    on_the_map(&stood, outside.x, outside.z),
    on_the_map(&stood, 0.0, 0.0),
  );
  let (half_width, half_depth) = plan.footprint.half_extent();

  for _ in 0..480 {
    player.step(FRAME, &forward(), &Look::default()).unwrap();

    let at = in_the_building(&stood, player.avatar().x * TILE, player.avatar().y * TILE);

    assert!(
      at.x.abs() >= half_width + Walker::AVATAR.radius - 1e-6
        || at.z.abs() >= half_depth + Walker::AVATAR.radius - 1e-6,
      "inside the walls at {at:?}"
    );
    // Out in the weather the whole way.
    assert!(!player.followed().indoors, "taken as indoors at {at:?}");
  }
}

#[test]
fn standing_still_in_a_room_the_camera_swings_round_to_where_the_room_has_space() {
  let step = 30_f64.to_radians();

  // A common hall is wide enough that the camera has 3 m behind the avatar whichever way
  // it is turned a step inside the door: there is nothing for it to swing for.
  for kind in [BuildingKind::Chapel, BuildingKind::GreatHall] {
    let (plan, stood) = first(kind);
    let opening = plan.entrances().next().expect("a way in");
    let frame = plan.opening_frame(opening).unwrap();
    // A step in through the door, with the wall the door is in close behind.
    let outside = frame.origin + frame.z * 6.0;
    let within = frame.origin - frame.z * 1.5;
    let mut player = walker_toward(
      on_the_map(&stood, outside.x, outside.z),
      on_the_map(&stood, within.x, within.z),
    );
    let room_behind = |player: &Player| {
      let camera = player.camera();
      let avatar = player.avatar();

      (camera.east_meters - avatar.x * TILE).hypot(camera.south_meters - avatar.y * TILE)
    };
    let still = |player: &mut Player, frames: u32| {
      for _ in 0..frames {
        player
          .step(FRAME, &AvatarInput::default(), &Look::default())
          .unwrap();
      }
    };

    for _ in 0..300 {
      player.step(FRAME, &forward(), &Look::default()).unwrap();
    }

    // The camera turned round the avatar to where it has least room: against a wall.
    let mut least = (0, f64::INFINITY);

    for turn in 1..=12 {
      player.orbit_camera(step).unwrap();
      least = if room_behind(&player) < least.1 {
        (turn, room_behind(&player))
      } else {
        least
      };
    }

    player.orbit_camera(f64::from(least.0) * step).unwrap();

    let crowded = room_behind(&player);

    // Two seconds standing still.
    still(&mut player, 240);

    let after = room_behind(&player);

    assert!(
      crowded < 2.0,
      "{kind:?}: never crowded, {crowded} m at the least"
    );
    assert!(
      after > crowded + 0.5,
      "{kind:?}: {crowded} m behind the avatar against the wall, {after} m after standing"
    );
  }
}
