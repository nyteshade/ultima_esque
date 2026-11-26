//! `rules::frame_step` against `renderer/frame-step.js`. Bit for bit.

use fixture_support::Fixture;
use rules::frame_step::{frame_length, frame_step};

/// Cases in the `frameLength` group of `frame-step.json`, as `npm run fixtures` reports them.
const FRAME_LENGTH_CASES: usize = 59;

/// Cases in the `frameStep` group of `frame-step.json`, as `npm run fixtures` reports them.
const FRAME_STEP_CASES: usize = 296;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("frame-step").group_names(),
    ["frameLength", "frameStep"]
  );
}

#[test]
fn frame_length_gives_no_length_to_a_frame_that_is_not_a_finite_number() {
  Fixture::tracked("frame-step").check("frameLength", FRAME_LENGTH_CASES, |args| {
    frame_length(args[0].number()).into()
  });
}

#[test]
fn frame_step_takes_a_frame_to_have_lasted_as_long() {
  Fixture::tracked("frame-step").check("frameStep", FRAME_STEP_CASES, |args| {
    frame_step(args[0].number(), args[1].number()).into()
  });
}
