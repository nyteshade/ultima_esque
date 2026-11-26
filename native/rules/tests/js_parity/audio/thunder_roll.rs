//! `rules::audio` thunder against `renderer/audio/thunder-roll.js`. Everything is
//! compared bit for bit: the rule is plain arithmetic.

use super::values::{WrittenDraws, assert_figures};
use fixture_support::{Fixture, JsValue};
use rules::audio::{
  THUNDER_ATTACK_SECONDS, THUNDER_CLOSE_SECONDS, THUNDER_END_LEVEL, THUNDER_FADE_SECONDS,
  THUNDER_FILTER, THUNDER_FROM, THUNDER_LEVEL, THUNDER_RATE, THUNDER_SECONDS, THUNDER_START_RANGE,
  THUNDER_TO, thunder_level, thunder_plan,
};

/// Cases in the `thunderLevel` group of `audio-thunder-roll.json`, as the generator
/// reports them.
const THUNDER_LEVEL_CASES: usize = 385;
/// Cases in the `thunderPlan` group.
const THUNDER_PLAN_CASES: usize = 120;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("audio-thunder-roll").group_names(),
    ["thunderLevel", "thunderPlan"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("audio-thunder-roll").extra("constants");

  assert_eq!(
    constants.field("THUNDER_FILTER").text(),
    THUNDER_FILTER.name()
  );
  assert_figures(
    &constants,
    &[
      ("THUNDER_RATE", THUNDER_RATE),
      ("THUNDER_FROM", THUNDER_FROM),
      ("THUNDER_TO", THUNDER_TO),
      ("THUNDER_CLOSE_SECONDS", THUNDER_CLOSE_SECONDS),
      ("THUNDER_ATTACK_SECONDS", THUNDER_ATTACK_SECONDS),
      ("THUNDER_END_LEVEL", THUNDER_END_LEVEL),
      ("THUNDER_FADE_SECONDS", THUNDER_FADE_SECONDS),
      ("THUNDER_START_RANGE", THUNDER_START_RANGE),
      ("THUNDER_SECONDS", THUNDER_SECONDS),
      ("THUNDER_LEVEL", THUNDER_LEVEL),
    ],
  );
}

#[test]
fn thunder_further_off_is_as_much_fainter() {
  Fixture::tracked("audio-thunder-roll").check("thunderLevel", THUNDER_LEVEL_CASES, |args| {
    thunder_level(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_roll_of_thunder_is_worked_out_the_same() {
  Fixture::tracked("audio-thunder-roll").check("thunderPlan", THUNDER_PLAN_CASES, |args| {
    let mut draws = WrittenDraws::read(&args[1]);
    let plan = thunder_plan(args[0].number(), &mut || draws.next());

    JsValue::object([
      (
        "plan",
        JsValue::object([("level", plan.level.into()), ("offset", plan.offset.into())]),
      ),
      ("taken", draws.taken()),
    ])
  });
}
