//! The soundscape hands the mixer what the rules work out, in the browser's order.

use rules::audio::{
  SoundEvents, SoundScene, THUNDER_LEVEL, Underfoot, gust_swing, gust_tune, layer_levels,
  sea_swell, thunder_level,
};
use sound::{Command, Soundscape};

use crate::measure::random;

/// A walk through a forest in light rain at dawn.
fn forest_walk() -> SoundScene {
  SoundScene {
    speed: 1.5,
    on_foot: true,
    surface: Underfoot::Grass,
    rain: 0.2,
    wind: 0.3,
    surf: 0.0,
    underwater: false,
    sheltered: false,
    day: 0.6,
    life: 1.0,
    fire: 0.0,
    frogs: false,
    chorus: 0.8,
  }
}

#[test]
fn each_frame_eases_the_layers_to_the_rules_levels_first() {
  let mut soundscape = Soundscape::new(1.0);
  let mut commands = Vec::new();
  let scene = forest_walk();
  let dt = 1.0 / 60.0;

  soundscape.update(dt, &scene, &mut random(1), &mut commands);

  assert_eq!(
    commands[0],
    Command::Levels {
      levels: layer_levels(&scene, sea_swell(dt), gust_swing(dt)),
      gust_tune: gust_tune(scene.wind),
    }
  );
}

/// Over ten seconds of the walk, the soundscape gives one burst for every step and one
/// tone for every tone of every call the rules' own events give, drawing the same chances.
#[test]
fn the_short_sounds_are_the_rules_events_one_command_to_a_tone() {
  let mut soundscape = Soundscape::new(1.0);
  let mut events = SoundEvents::new();
  let (mut ours, mut theirs) = (random(11), random(11));
  let (mut bursts, mut tones, mut expected_bursts, mut expected_tones) = (0, 0, 0, 0);
  let scene = forest_walk();

  for _ in 0..600 {
    let mut commands = Vec::new();

    soundscape.update(1.0 / 60.0, &scene, &mut ours, &mut commands);

    for command in &commands {
      match command {
        Command::Burst(_) => bursts += 1,
        Command::Tone { .. } => tones += 1,
        _ => {}
      }
    }

    for sound in events.update(1.0 / 60.0, &scene, &mut theirs) {
      match sound {
        rules::audio::Sound::Step(_) | rules::audio::Sound::Crackle(_) => expected_bursts += 1,
        rules::audio::Sound::Bird(call)
        | rules::audio::Sound::Cricket(call)
        | rules::audio::Sound::Frog(call) => expected_tones += call.tones.len(),
      }
    }
  }

  // About two steps a second at 1.5 m/s, and the dawn chorus in full voice.
  assert!(bursts > 15, "{bursts} footsteps in ten seconds");
  assert!(tones > 20, "{tones} tones in ten seconds");
  assert_eq!((bursts, tones), (expected_bursts, expected_tones));
}

/// Thunder is as loud as the rules say for the listener at the last update: none under
/// the sea, where no roll is started and no chance drawn.
#[test]
fn thunder_is_as_loud_as_the_rules_say_and_none_under_the_sea() {
  let mut soundscape = Soundscape::new(1.0);
  let mut draws = 0;
  let mut counted = || {
    draws += 1;

    0.5
  };

  // Before any update the whole of the weather is heard.
  match soundscape.thunder(1.0, &mut counted) {
    Some(Command::Thunder { delay, plan }) => {
      assert_eq!(delay, 1.0);
      assert_eq!(plan.level, thunder_level(1.0, 1.0));
      assert_eq!(plan.level, THUNDER_LEVEL / 2.0);
    }
    other => panic!("expected thunder, got {other:?}"),
  }

  let mut commands = Vec::new();

  soundscape.update(
    1.0 / 60.0,
    &SoundScene {
      underwater: true,
      ..forest_walk()
    },
    &mut random(2),
    &mut commands,
  );

  assert_eq!(soundscape.thunder(1.0, &mut counted), None);
  assert_eq!(draws, 1);
}
