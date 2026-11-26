//! `rules::audio` short sounds against `renderer/audio/soundscape-events.js`. Everything
//! is compared bit for bit: the rule is plain arithmetic, and the draws are the same ones
//! in the same order.

use super::values::{WrittenDraws, assert_figures, burst, call, scene};
use fixture_support::{Fixture, JsValue};
use rules::audio::{
  BIRD_LEVEL, BIRD_WAIT, BIRD_WAIT_RANGE, BIRDS_EARLIER, BIRDS_FROM_DAY, BIRDS_HUSHED_BY_RAIN,
  CALLS_FROM_LIFE, CHORUS_LOUDER, CHORUS_OFTENER, CRACKLE, CRACKLE_LEVEL, CRACKLE_WAIT,
  CRACKLE_WAIT_RANGE, CRICKET_LEVEL, FASTEST_STRIDES, FIRST_CALL_SECONDS, FIRST_CRACKLE_SECONDS,
  FROG_LEVEL, FROG_SHARE, METERS_PER_STRIDE, NIGHT_WAIT, NIGHT_WAIT_RANGE, NO_CALL_SECONDS,
  STEPS_FROM_SPEED, STEPS_PER_STRIDE, Sound, SoundEvents, SoundScene, Underfoot, step_shape,
};
use world::rng::Mulberry32;

/// Long scripted runs in the `runs` group of `audio-soundscape-events.json`.
const RUNS: usize = 6;
/// Cases in the `openings` group: a few frames from the start, on each threshold.
const OPENINGS: usize = 48;

/// One short sound as the JavaScript writes it: its kind and its figures.
fn sound(sound: &Sound) -> JsValue {
  let plan = match sound {
    Sound::Step(plan) | Sound::Crackle(plan) => burst(plan),
    Sound::Bird(made) | Sound::Cricket(made) | Sound::Frog(made) => call(made),
  };

  JsValue::object([("kind", sound.kind().into()), ("plan", plan)])
}

/// Where the timing stands, as the fixture lists it: `[stride, nextCall, nextCrackle]`.
fn timers(events: &SoundEvents) -> JsValue {
  events.timers().into_iter().map(JsValue::from).collect()
}

/// Plays a long run of the fixture: the frames name their scene by its place in a list,
/// and the draws come from the seeded generator. Gives each frame in which a sound
/// started with its sounds and where the timing then stood, where it stood at the end,
/// and the draw that follows the last one taken.
fn played(args: &[JsValue]) -> JsValue {
  let mut generator = Mulberry32::new(args[0].count());
  let mut random = || generator.next_f64();
  let scenes: Vec<SoundScene> = args[1].list().iter().map(scene).collect();
  let mut events = SoundEvents::new();
  let mut heard = Vec::new();

  for (frame, step) in args[2].list().iter().enumerate() {
    let step = step.list();
    let at = &scenes[usize::try_from(step[1].count()).unwrap()];
    let sounds = events.update(step[0].number(), at, &mut random);

    if !sounds.is_empty() {
      heard.push(
        [
          JsValue::from(u32::try_from(frame).unwrap()),
          sounds.iter().map(sound).collect(),
          timers(&events),
        ]
        .into_iter()
        .collect::<JsValue>(),
      );
    }
  }

  JsValue::object([
    ("heard", heard.into_iter().collect()),
    ("timers", timers(&events)),
    ("next", random().into()),
  ])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("audio-soundscape-events").group_names(),
    ["openings", "runs"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let fixture = Fixture::tracked("audio-soundscape-events");
  let constants = fixture.extra("constants");
  let crackle = constants.field("CRACKLE");

  assert_eq!(crackle.field("type").text(), CRACKLE.filter.name());
  assert_figures(
    crackle,
    &[
      ("frequency", CRACKLE.frequency),
      ("q", CRACKLE.q.unwrap()),
      ("seconds", CRACKLE.seconds),
    ],
  );
  assert_figures(
    &constants,
    &[
      ("STEPS_FROM_SPEED", STEPS_FROM_SPEED),
      ("METERS_PER_STRIDE", METERS_PER_STRIDE),
      ("FASTEST_STRIDES", FASTEST_STRIDES),
      ("STEPS_PER_STRIDE", STEPS_PER_STRIDE),
      ("FIRST_CALL_SECONDS", FIRST_CALL_SECONDS),
      ("NO_CALL_SECONDS", NO_CALL_SECONDS),
      ("CALLS_FROM_LIFE", CALLS_FROM_LIFE),
      ("BIRDS_FROM_DAY", BIRDS_FROM_DAY),
      ("BIRDS_EARLIER", BIRDS_EARLIER),
      ("BIRD_LEVEL", BIRD_LEVEL),
      ("BIRDS_HUSHED_BY_RAIN", BIRDS_HUSHED_BY_RAIN),
      ("CHORUS_LOUDER", CHORUS_LOUDER),
      ("BIRD_WAIT", BIRD_WAIT),
      ("BIRD_WAIT_RANGE", BIRD_WAIT_RANGE),
      ("CHORUS_OFTENER", CHORUS_OFTENER),
      ("FROG_SHARE", FROG_SHARE),
      ("FROG_LEVEL", FROG_LEVEL),
      ("CRICKET_LEVEL", CRICKET_LEVEL),
      ("NIGHT_WAIT", NIGHT_WAIT),
      ("NIGHT_WAIT_RANGE", NIGHT_WAIT_RANGE),
      ("FIRST_CRACKLE_SECONDS", FIRST_CRACKLE_SECONDS),
      ("CRACKLE_LEVEL", CRACKLE_LEVEL),
      ("CRACKLE_WAIT", CRACKLE_WAIT),
      ("CRACKLE_WAIT_RANGE", CRACKLE_WAIT_RANGE),
    ],
  );
}

#[test]
fn every_surface_sounds_the_same_underfoot() {
  let fixture = Fixture::tracked("audio-soundscape-events");
  let steps = fixture.extra("constants");
  let surfaces = fixture.extra("surfaces");

  assert_eq!(surfaces.list().len(), Underfoot::ALL.len());

  for (name, surface) in surfaces.list().iter().zip(Underfoot::ALL) {
    let shape = step_shape(surface);
    let port = JsValue::object([
      ("type", shape.filter.name().into()),
      ("frequency", shape.frequency.into()),
      ("q", shape.q.unwrap().into()),
      ("level", shape.level.into()),
      ("seconds", shape.seconds.into()),
    ]);

    assert_eq!(name.text(), surface.name());
    assert!(
      steps.field("STEPS").field(surface.name()).same_as(&port),
      "{name:?}"
    );
  }
}

#[test]
fn steps_calls_and_crackles_start_in_the_same_frames_with_the_same_figures() {
  Fixture::tracked("audio-soundscape-events").check("runs", RUNS, played);
}

#[test]
fn the_first_frames_sit_on_each_threshold_the_same() {
  Fixture::tracked("audio-soundscape-events").check("openings", OPENINGS, |args| {
    let mut draws = WrittenDraws::read(&args[1]);
    let mut events = SoundEvents::new();
    let mut stood = Vec::new();
    let sounds: JsValue = args[0]
      .list()
      .iter()
      .map(|step| {
        let step = step.list();
        let started = events.update(step[0].number(), &scene(&step[1]), &mut || draws.next());

        stood.push(timers(&events));

        started.iter().map(sound).collect::<JsValue>()
      })
      .collect();

    JsValue::object([
      ("sounds", sounds),
      ("timers", stood.into_iter().collect()),
      ("taken", draws.taken()),
    ])
  });
}
