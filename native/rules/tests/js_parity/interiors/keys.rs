//! `rules::keys` against `renderer/key-bindings.js`. Bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::keys::{
  DOUBLE_TAP_MS, DoubleTap, Met, SKIP_HOURS, SPEECH_SECONDS, Speech, action_for, hail_number,
  spoken_to, working_daylight,
};
use std::cell::Cell;

/// Cases in each group of `keys.json`, as the generator reports them.
const ACTION_CASES: usize = 26;
/// See [`ACTION_CASES`].
const DOUBLE_TAP_CASES: usize = 10;
/// See [`ACTION_CASES`].
const SPEECH_CASES: usize = 4;
/// See [`ACTION_CASES`].
const WORKING_DAYLIGHT_CASES: usize = 49;
/// See [`ACTION_CASES`].
const HAIL_CASES: usize = 84;
/// See [`ACTION_CASES`].
const SPOKEN_TO_CASES: usize = 72;

/// The posts the fixture gives the people it has met.
const POSTS: [&str; 2] = ["miller", "angler"];

/// Someone met, as the fixture holds them, or `None` where it holds nobody.
fn met(value: &JsValue) -> Option<Met> {
  (!value.is_missing()).then(|| Met {
    x: value.field("x").number(),
    y: value.field("y").number(),
    trade: match value {
      JsValue::Object(entries) => entries
        .get("trade")
        .map(|trade| *POSTS.iter().find(|post| **post == trade.text()).unwrap()),
      _ => None,
    },
  })
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("keys").group_names(),
    [
      "actionFor",
      "doubleTap",
      "hailNumber",
      "speech",
      "spokenTo",
      "workingDaylight"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("keys").extra("constants");

  for (name, value) in [
    ("DOUBLE_TAP_MS", DOUBLE_TAP_MS),
    ("SPEECH_SECONDS", SPEECH_SECONDS),
    ("SKIP_HOURS", SKIP_HOURS),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn every_binding_in_the_javascript_table_is_bound_the_same() {
  let JsValue::Object(bindings) = Fixture::tracked("keys").extra("bindings") else {
    panic!("the bindings are not a table");
  };

  assert_eq!(bindings.len(), 12);

  for (code, action) in &bindings {
    assert_eq!(
      action_for(code).map(|action| action.id()),
      Some(action.text()),
      "{code}"
    );
  }
}

#[test]
fn a_key_does_the_same_thing_or_nothing() {
  Fixture::tracked("keys").check("actionFor", ACTION_CASES, |args| {
    action_for(args[0].text()).map_or(JsValue::Undefined, |action| action.id().into())
  });
}

#[test]
fn two_taps_count_as_a_double_tap_over_the_same_gap() {
  Fixture::tracked("keys").check("doubleTap", DOUBLE_TAP_CASES, |args| {
    let mut taps = DoubleTap::new();

    args[0]
      .list()
      .iter()
      .map(|now| taps.tap(now.number()).into())
      .collect()
  });
}

#[test]
fn what_was_said_stays_on_screen_as_long() {
  Fixture::tracked("keys").check("speech", SPEECH_CASES, |args| {
    let mut speech = Speech::new();

    args[0]
      .list()
      .iter()
      .map(|step| {
        let step = step.list();

        match step[0].text() {
          "say" => speech.say(step[1].text()),
          _ => speech.tick(step[1].number()),
        }

        speech.speech().as_str().into()
      })
      .collect()
  });
}

#[test]
fn people_at_work_go_by_the_same_daylight_and_say_the_same() {
  let fixture = Fixture::tracked("keys");

  fixture.check("workingDaylight", WORKING_DAYLIGHT_CASES, |args| {
    working_daylight(args[0].number(), args[1].number()).into()
  });
  fixture.check("hailNumber", HAIL_CASES, |args| {
    hail_number(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn the_use_key_speaks_to_the_same_person_or_uses_the_door() {
  Fixture::tracked("keys").check("spokenTo", SPOKEN_TO_CASES, |args| {
    let asked = Cell::new(false);
    let hailed = spoken_to(
      args[0].boolean(),
      args[1].boolean(),
      args[2].boolean(),
      met(&args[3]),
      || {
        asked.set(true);

        met(&args[4])
      },
    );

    JsValue::object([
      (
        "met",
        hailed.map_or(JsValue::Null, |hailed| {
          JsValue::object([("who", hailed.who.into()), ("trade", hailed.trade.into())])
        }),
      ),
      ("asked", asked.get().into()),
    ])
  });
}
