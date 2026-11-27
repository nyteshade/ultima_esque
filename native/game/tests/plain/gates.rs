//! The gates at the waystones as the game has them: where a frame draws their light, the
//! avatar carried through one, and the day that opens them moved on by a frame's time.

use std::sync::Arc;

use game::{
  BenchFrame, FIXED_STEP_SECONDS, Followed, FrameWater, GateFrame, GateSight, Land, Player,
  Subject, day_passes,
};
use models::Monument;
use render::Camera;
use rules::Look;
use rules::avatar::AvatarInput;
use rules::day_clock::{DAY_SECONDS, DayClock};
use rules::gate_crossing::{ARRIVE_AWAY, ARRIVE_RINGS, ARRIVE_STEP, GATE_RADIUS};
use rules::waystone_gates::{
  GATE_LIFT, GATE_MONTH, GateRings, GateSky, gate_lights, gate_rings, gate_state,
};
use world::World;
use world::wrap::nearest_wrapped_delta;

use crate::meridian::meridian;

/// The picture's shape the players of these tests are made for.
const ASPECT: f64 = 16.0 / 9.0;

/// The tide at mean sea level, in meters above it: the tide is no part of these tests.
const MEAN_TIDE: f64 = 0.0;

/// An hour of the night, when the moon is up and the sun down, so every gate stands open.
const NIGHT: f64 = 22.0;

/// An hour of the day, when every gate is shut.
const DAY: f64 = 12.0;

/// The world's first landmark of the kind `waystone` whose stone has a gate, as its place
/// among the rings' stones: found by its kind, so it holds in a world drawn again.
fn a_waystone(world: &World, rings: &GateRings) -> usize {
  let landmark = world
    .manifest
    .landmarks
    .iter()
    .position(|landmark| landmark.kind == "waystone")
    .expect("the world has a waystone");

  rings
    .stones
    .iter()
    .position(|stone| stone.landmark == landmark && stone.ring.is_some())
    .expect("the world's first waystone is in a ring")
}

/// A frame that follows an avatar standing at a place, in tiles.
fn standing_at(x_tiles: f64, y_tiles: f64) -> BenchFrame {
  BenchFrame {
    camera: Camera::new(x_tiles * 10.0, 100.0, y_tiles * 10.0 + 14.0, 0.0, 0.0),
    figure: None,
    follows: Some(Followed {
      x_tiles,
      y_tiles,
      altitude_meters: 0.0,
      distance_meters: 14.0,
      indoors: false,
    }),
    water: FrameWater::unmarked(3.0, MEAN_TIDE),
    gate: GateFrame::default(),
  }
}

/// How far a place is from a stone, in meters, the nearest way round the map.
fn meters_from(world: &World, rings: &GateRings, stone: usize, x: f64, y: f64) -> f64 {
  let manifest = &world.manifest;
  let stone = &rings.stones[stone];

  nearest_wrapped_delta(stone.x, x, f64::from(manifest.width_tiles)).hypot(nearest_wrapped_delta(
    stone.y,
    y,
    f64::from(manifest.height_tiles),
  )) * manifest.tile_size_meters
}

#[test]
fn an_open_gates_light_stands_where_the_rule_puts_it_in_the_ring_the_land_stood() {
  let world = meridian();
  let land = Arc::new(Land::new(world.clone(), 1.0));
  let mut sight = GateSight::new(&world, Some(land.clone()));
  let stone = a_waystone(&world, sight.rings());
  let at = sight.rings().stones[stone].clone();
  // A few paces south of the stone.
  let view = standing_at(at.x, at.y + 1.4);
  let clock = DayClock::at_hour(NIGHT);
  let ruled = gate_lights(
    &world.manifest,
    sight.rings(),
    at.x,
    at.y + 1.4,
    &GateSky::at(clock.hour, clock.days),
    view.water.seconds,
  );
  let light = ruled
    .gates
    .iter()
    .find(|light| light.stone == stone)
    .expect("the gate at hand is open by night");
  // Laid out first, as the chunk builder's threads lay it out before the frame draws its
  // gate: the frame's own thread only reads what is laid out (`Land::site_built`).
  let stood = land
    .site(at.landmark)
    .unwrap()
    .standings
    .iter()
    .find(|stood| matches!(stood.subject, Subject::Monument(Monument::Waystone)))
    .cloned()
    .expect("the land stands a waystone for the landmark");
  let ovals = sight.frame(&world, &clock, &view).unwrap();

  // One oval for each gate the rule shows, in its order.
  assert_eq!(ovals.len(), ruled.gates.len());
  assert!(ruled.gates.len() <= sight.rings().stones.len());

  let place = ruled.gates.iter().position(|light| light.stone == stone);
  let oval = ovals[place.unwrap()];

  // Over the ground where the rule says, which is the stone's own place.
  assert_eq!(oval.position[0], light.position[0]);
  assert_eq!(oval.position[2], light.position[2]);
  assert_eq!(oval.position[0], at.x * world.manifest.tile_size_meters);
  // As high above the foot of the stone the land stood as the rule lifts it, and turned
  // as that stone's ring is.
  assert_eq!(oval.position[1], stood.y + GATE_LIFT);
  assert_eq!(oval.turn, stood.turn);
  assert_eq!(oval.color, light.color);
  assert!(oval.color.iter().all(|part| *part > 0.0));

  // The land stands the stone on the ground the rule's own height is of, give or take
  // the fall of the ground under its plinth.
  assert!(
    (oval.position[1] - light.position[1]).abs() < 2.0,
    "{} against the rule's {}",
    oval.position[1],
    light.position[1]
  );

  // On bare ground the rule's own height is kept.
  let bare = GateSight::new(&world, None)
    .frame(&world, &clock, &view)
    .unwrap();

  assert_eq!(bare[place.unwrap()].position, light.position);
}

#[test]
fn no_gate_is_drawn_by_day() {
  let world = meridian();
  let mut sight = GateSight::new(&world, None);
  let stone = a_waystone(&world, sight.rings());
  let at = sight.rings().stones[stone].clone();
  let ovals = sight
    .frame(
      &world,
      &DayClock::at_hour(DAY),
      &standing_at(at.x, at.y + 1.4),
    )
    .unwrap();

  assert!(ovals.is_empty());
}

#[test]
fn an_avatar_set_down_in_an_open_gate_is_carried_to_the_stone_it_leads_to_through_the_dark() {
  let world = meridian();
  let rings = gate_rings(&world.manifest.landmarks, GATE_MONTH);
  let stone = a_waystone(&world, &rings);
  let at = &rings.stones[stone];
  let clock = DayClock::at_hour(NIGHT);
  let bound = gate_state(&rings, stone, &GateSky::at(clock.hour, clock.days))
    .destination
    .expect("the gate leads somewhere tonight");
  // A pace and a half from the stone's middle: inside the gate.
  let mut player = Player::new(world.clone(), None, at.x, at.y + 0.15, ASPECT, MEAN_TIDE).unwrap();

  player.keep_time(clock);
  assert!(meters_from(&world, &rings, stone, player.avatar().x, player.avatar().y) < GATE_RADIUS);

  let mut darkest: f64 = 0.0;
  let mut rose = true;
  let mut crossed_at = None;

  // Three seconds: the fade out takes half of one and the fade in seven tenths.
  for frame in 0..360 {
    let before = player.gate().dark;

    player
      .step(
        FIXED_STEP_SECONDS,
        &AvatarInput::default(),
        &Look::default(),
      )
      .unwrap();

    let dark = player.gate().dark;
    let far = meters_from(&world, &rings, bound, player.avatar().x, player.avatar().y);

    if crossed_at.is_none() && far < 20.0 {
      // The avatar is moved on the frame the picture is wholly dark, and not before.
      assert_eq!(dark, 1.0, "frame {frame}");
      crossed_at = Some(frame);
    }

    // The dark only rises until the crossing and only falls after it.
    rose &= if crossed_at.is_none() {
      dark >= before
    } else {
      dark <= before || dark == 1.0
    };
    darkest = darkest.max(dark);
  }

  let far = meters_from(&world, &rings, bound, player.avatar().x, player.avatar().y);

  assert!(rose);
  assert_eq!(darkest, 1.0);
  // The first frame finds the avatar in the gate; the sixty after it are the half second
  // of fading out, at 120 frames a second.
  assert_eq!(crossed_at, Some(60));
  assert_eq!(player.gate().dark, 0.0);
  // Set down beside the far stone, as near as the rule's first ring of places and no
  // farther than its last.
  assert!(
    (ARRIVE_AWAY - 0.01..=ARRIVE_AWAY + f64::from(ARRIVE_RINGS - 1) * ARRIVE_STEP + 0.01)
      .contains(&far),
    "{far} m from the stone arrived at"
  );
  // Standing on the ground there, clear of the gate it came out of, which says where it
  // leads in its turn.
  assert!(!player.avatar().flying && !player.avatar().swimming);
  assert!(far > GATE_RADIUS);
  assert!(
    player.gate().notice.starts_with("The gate leads to ")
      || player.gate().notice.starts_with("Every gate leads here"),
    "{:?}",
    player.gate().notice
  );
}

#[test]
fn nothing_happens_to_an_avatar_set_down_at_a_shut_gate() {
  let world = meridian();
  let rings = gate_rings(&world.manifest.landmarks, GATE_MONTH);
  let stone = a_waystone(&world, &rings);
  let at = &rings.stones[stone];

  // Told that it is day, and told nothing: a player starts on the browser's morning.
  for clock in [Some(DayClock::at_hour(DAY)), None] {
    let mut player =
      Player::new(world.clone(), None, at.x, at.y + 0.15, ASPECT, MEAN_TIDE).unwrap();

    if let Some(clock) = clock {
      player.keep_time(clock);
    }

    let (x, y) = (player.avatar().x, player.avatar().y);

    for _ in 0..240 {
      player
        .step(
          FIXED_STEP_SECONDS,
          &AvatarInput::default(),
          &Look::default(),
        )
        .unwrap();
      assert_eq!(player.gate().dark, 0.0);
    }

    assert_eq!((player.avatar().x, player.avatar().y), (x, y));
    assert!(
      player
        .gate()
        .notice
        .starts_with("The gate opens at moonrise"),
      "{:?}",
      player.gate().notice
    );
  }
}

#[test]
fn the_day_moves_on_by_all_the_time_a_frame_took_however_long() {
  let start = DayClock::at_hour(10.0);
  let hours = |clock: &DayClock| (clock.days - start.days) * 24.0 + clock.hour - start.hour;

  // An ordinary frame, a stalled one of two seconds, and a minute away: a minute of real
  // time is an hour of the day.
  for seconds in [1.0 / 120.0, 0.1, 2.0, 60.0] {
    let mut clock = start;

    day_passes(&mut clock, seconds);
    assert!(
      (hours(&clock) - seconds / DAY_SECONDS * 24.0).abs() < 1e-9,
      "{seconds} s moved the day {} hours",
      hours(&clock)
    );
  }

  // Past midnight, and past two.
  let mut clock = start;

  day_passes(&mut clock, DAY_SECONDS * 2.0);
  assert_eq!(clock.days, start.days + 2.0);
  assert!((clock.hour - start.hour).abs() < 1e-6);

  // No time, time run backwards and no number at all move nothing.
  for seconds in [0.0, -3.0, f64::NAN, f64::INFINITY] {
    let mut clock = start;

    day_passes(&mut clock, seconds);
    assert_eq!(clock, start);
  }
}
