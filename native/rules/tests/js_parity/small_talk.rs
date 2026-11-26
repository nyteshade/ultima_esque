//! `rules::interiors::small_talk` against `renderer/interiors/small-talk.js`.

use fixture_support::{Fixture, JsValue};
use rules::interiors::Air;
use rules::interiors::small_talk::small_talk;

/// Cases in the `smallTalk` group of `small-talk.json`, as `npm run fixtures` reports
/// them.
const SMALL_TALK_CASES: usize = 2940;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("small-talk").group_names(), ["smallTalk"]);
}

#[test]
fn small_talk_says_the_same_line_letter_for_letter() {
  Fixture::tracked("small-talk").check("smallTalk", SMALL_TALK_CASES, |args| {
    let air = Air {
      fall: args[1].number(),
      day: args[2].number(),
      hour: args[3].number(),
    };
    let trade = (!args[4].is_missing()).then(|| args[4].text());

    small_talk(args[0].number(), &air, trade).map_or(JsValue::Undefined, JsValue::from)
  });
}
