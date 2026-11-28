//! The sound's side of the game: its flags, who listens, and the file `--render-sound`
//! writes.

use game::{GameError, HeardRoom, Hearer, Mode, Options, render_sound};
use models::{BuildingKind, BuildingPlan};
use rules::atmosphere::Conditions;
use rules::audio::Underfoot;
use rules::day_clock::DayClock;
use world::World;

/// Parses a command line written as one string of space-separated arguments.
fn parse(line: &str) -> Result<Options, GameError> {
  Options::from_arguments(line.split_whitespace().map(str::to_owned))
}

#[test]
fn sound_plays_in_the_window_and_not_for_a_bench_unless_asked() {
  let plain = parse("").unwrap();

  assert!(plain.sound.plays(false));
  assert!(!plain.sound.plays(true));
  assert_eq!(plain.sound.volume, 1.0);
  assert!(!parse("--no-sound").unwrap().sound.plays(false));
  assert!(parse("--sound").unwrap().sound.plays(true));
  assert_eq!(parse("--volume 0.3").unwrap().sound.volume, 0.3);
}

#[test]
fn a_volume_outside_nothing_to_full_and_an_unknown_building_are_refused() {
  for line in [
    "--volume 1.5",
    "--volume -0.1",
    "--volume loud",
    "--inside palace",
  ] {
    assert!(
      matches!(parse(line), Err(GameError::Argument(_))),
      "{line} was taken"
    );
  }

  assert_eq!(
    parse("--inside cottage").unwrap().sound.inside,
    Some(BuildingKind::Cottage)
  );
}

#[test]
fn render_sound_is_a_job_of_its_own() {
  assert_eq!(
    parse("--render-sound out.wav --seconds 3").unwrap().mode,
    Mode::RenderSound("out.wav".into())
  );

  for line in [
    "--render-sound out.wav --screenshot out.png",
    "--render-sound out.wav --bench route.json",
  ] {
    assert!(
      matches!(parse(line), Err(GameError::Argument(_))),
      "{line} was taken"
    );
  }
}

/// A room of a cottage is heard as the rules' `listen_indoors` hears one: on boards, under
/// a roof that lets in a share of the weather, with the hearth burning; the same room
/// with no hearth in its plan has no fire.
#[test]
fn a_hearer_in_a_room_hears_the_room() {
  let options = parse("").unwrap();
  let world = World::load(&options.world).unwrap();
  let landmark = &world.manifest.landmarks[0];
  let hearer = Hearer {
    x: landmark.x,
    y: landmark.y,
    altitude: 0.0,
    speed: 0.0,
    flying: false,
    swimming: false,
    room: Some(HeardRoom {
      kind: BuildingKind::Cottage,
      hearth: true,
      dungeon: None,
    }),
    underwater: false,
  };
  let rain = Conditions {
    fall: 0.7,
    ..Conditions::CLEAR
  };
  let scene = hearer
    .scene(&world, &DayClock::at_hour(12.0), &rain)
    .unwrap();

  assert!(scene.sheltered);
  assert_eq!(scene.surface, Underfoot::Wood);
  assert!(scene.fire > 0.0);
  assert_eq!(scene.wind, 0.0);
  assert_eq!(scene.life, 0.0);

  let outside = Hearer {
    room: None,
    ..hearer
  }
  .scene(&world, &DayClock::at_hour(12.0), &rain)
  .unwrap();

  assert!(!outside.sheltered);
  assert_eq!(outside.fire, 0.0);

  let cold = Hearer {
    room: Some(HeardRoom {
      kind: BuildingKind::Cottage,
      hearth: false,
      dungeon: None,
    }),
    ..hearer
  }
  .scene(&world, &DayClock::at_hour(12.0), &rain)
  .unwrap();

  assert!(cold.sheltered);
  assert_eq!(cold.fire, 0.0);
}

/// A building's room is heard with a fire only where its plan has a hearth: a cottage,
/// an inn and a town house have one, a shed and a stable none.
#[test]
fn only_a_building_whose_plan_has_a_hearth_is_heard_with_a_fire() {
  let heard = |kind| HeardRoom::of(&BuildingPlan::of(kind, 1, &BuildingPlan::usual_style(kind)));

  for kind in [
    BuildingKind::Cottage,
    BuildingKind::Inn,
    BuildingKind::TownHouse,
  ] {
    assert!(heard(kind).hearth, "{kind:?}");
    assert_eq!(heard(kind).kind, kind);
  }

  for kind in [BuildingKind::Shed, BuildingKind::Stable] {
    assert!(!heard(kind).hearth, "{kind:?}");
  }
}

/// One second of sound on bare ground is a WAV file of one second: its 44 bytes of header
/// and 48 000 frames of two 16-bit samples.
#[test]
fn render_sound_writes_the_seconds_asked_for() {
  let folder = std::env::temp_dir().join(format!("game-sound-test-{}", std::process::id()));

  std::fs::create_dir_all(&folder).unwrap();

  let path = folder.join("one-second.wav");
  let options = parse(&format!(
    "--render-sound {} --seconds 1 --bare --hour 12",
    path.display()
  ))
  .unwrap();
  let Mode::RenderSound(output) = &options.mode else {
    panic!("expected a sound render, got {:?}", options.mode);
  };

  render_sound(&options, output).unwrap();

  let bytes = std::fs::read(&path).unwrap();

  assert_eq!(bytes.len(), 44 + 48_000 * 4);
  assert_eq!(&bytes[0..4], b"RIFF");
  // Clear weather out of doors: never silent, and nowhere near full scale.
  let loudest = bytes[44..]
    .as_chunks::<2>()
    .0
    .iter()
    .map(|pair| i16::from_le_bytes(*pair).unsigned_abs())
    .max()
    .unwrap();

  assert!(
    loudest > 0 && loudest < i16::MAX.unsigned_abs() / 2,
    "loudest {loudest}"
  );

  std::fs::remove_dir_all(&folder).unwrap();
}
