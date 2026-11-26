//! `rules::audio` wildlife calls against `renderer/audio/wildlife-calls.js`. Everything
//! is compared bit for bit: the rule is plain arithmetic.

use super::values::{WrittenDraws, assert_figures, call, voice};
use fixture_support::{Fixture, JsValue};
use rules::audio::{
  BIRD_FROM, BIRD_FROM_RANGE, BIRD_GAP, BIRD_GAP_RANGE, BIRD_NOTES, BIRD_NOTES_RANGE, BIRD_PITCH,
  BIRD_PITCH_RANGE, BIRD_SLIDE_SECONDS, BIRD_TO, BIRD_TO_RANGE, BIRD_VOICE, CRICKET_GAP,
  CRICKET_PITCH, CRICKET_PITCH_RANGE, CRICKET_PULSES, CRICKET_VOICE, FROG_GAP, FROG_PITCH,
  FROG_PITCH_RANGE, FROG_PULSES, FROG_PULSES_RANGE, FROG_RISE, FROG_VOICE, PAN_SPAN, WildlifeCall,
  bird_call_plan, cricket_chirp_plan, frog_croak_plan,
};

/// Cases in each of the three groups of `audio-wildlife-calls.json`, as the generator
/// reports them.
const CALLS_OF_EACH: usize = 160;

/// Runs one animal's rule over the written draws of a case and gives the call and how
/// many draws it took, as the fixture records them.
fn over(plan: impl Fn(f64, &mut dyn FnMut() -> f64) -> WildlifeCall, args: &[JsValue]) -> JsValue {
  let mut draws = WrittenDraws::read(&args[1]);
  let made = plan(args[0].number(), &mut || draws.next());

  JsValue::object([("call", call(&made)), ("taken", draws.taken())])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("audio-wildlife-calls").group_names(),
    ["birdCallPlan", "cricketChirpPlan", "frogCroakPlan"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("audio-wildlife-calls").extra("constants");

  for (name, port) in [
    ("BIRD_VOICE", BIRD_VOICE),
    ("CRICKET_VOICE", CRICKET_VOICE),
    ("FROG_VOICE", FROG_VOICE),
  ] {
    assert!(constants.field(name).same_as(&voice(&port)), "{name}");
  }

  assert_eq!(constants.field("CRICKET_PULSES").count(), CRICKET_PULSES);
  assert_figures(
    &constants,
    &[
      ("BIRD_SLIDE_SECONDS", BIRD_SLIDE_SECONDS),
      ("BIRD_PITCH", BIRD_PITCH),
      ("BIRD_PITCH_RANGE", BIRD_PITCH_RANGE),
      ("BIRD_NOTES", BIRD_NOTES),
      ("BIRD_NOTES_RANGE", BIRD_NOTES_RANGE),
      ("BIRD_GAP", BIRD_GAP),
      ("BIRD_GAP_RANGE", BIRD_GAP_RANGE),
      ("BIRD_FROM", BIRD_FROM),
      ("BIRD_FROM_RANGE", BIRD_FROM_RANGE),
      ("BIRD_TO", BIRD_TO),
      ("BIRD_TO_RANGE", BIRD_TO_RANGE),
      ("CRICKET_PITCH", CRICKET_PITCH),
      ("CRICKET_PITCH_RANGE", CRICKET_PITCH_RANGE),
      ("CRICKET_GAP", CRICKET_GAP),
      ("FROG_PITCH", FROG_PITCH),
      ("FROG_PITCH_RANGE", FROG_PITCH_RANGE),
      ("FROG_PULSES", FROG_PULSES),
      ("FROG_PULSES_RANGE", FROG_PULSES_RANGE),
      ("FROG_GAP", FROG_GAP),
      ("FROG_RISE", FROG_RISE),
      ("PAN_SPAN", PAN_SPAN),
    ],
  );
}

#[test]
fn a_bird_calls_the_same_whistles() {
  Fixture::tracked("audio-wildlife-calls").check("birdCallPlan", CALLS_OF_EACH, |args| {
    over(
      |level, random| bird_call_plan(level, &mut || random()),
      args,
    )
  });
}

#[test]
fn a_cricket_chirps_the_same_pulses() {
  Fixture::tracked("audio-wildlife-calls").check("cricketChirpPlan", CALLS_OF_EACH, |args| {
    over(
      |level, random| cricket_chirp_plan(level, &mut || random()),
      args,
    )
  });
}

#[test]
fn a_frog_croaks_the_same_pulses() {
  Fixture::tracked("audio-wildlife-calls").check("frogCroakPlan", CALLS_OF_EACH, |args| {
    over(
      |level, random| frog_croak_plan(level, &mut || random()),
      args,
    )
  });
}
