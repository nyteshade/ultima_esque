//! `rules::audio` easing and ramps against `renderer/audio/automation.js`.
//!
//! The easing calls `Math.exp`, and 23 of its answers in this fixture show the last place
//! in which the platform's differs from V8's (measured with Node 26.12 on macOS arm64),
//! so it is compared within the one tolerance of `Fixture::check_close`. The straight
//! ramp is plain arithmetic and is held bit for bit. The exponential ramp calls
//! `Math.pow`, and every answer of it here has JavaScript's bits and is held to them; if
//! another platform's power differs in the last place, the remedy is `check_close`.

use fixture_support::Fixture;
use rules::audio::{eased_toward, exponential_ramp, linear_ramp};

/// Cases in the `easedToward` group of `audio-automation.json`, as the generator reports
/// them.
const EASED_TOWARD_CASES: usize = 1556;
/// Cases in the `linearRamp` group.
const LINEAR_RAMP_CASES: usize = 1064;
/// Cases in the `exponentialRamp` group.
const EXPONENTIAL_RAMP_CASES: usize = 1696;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("audio-automation").group_names(),
    ["easedToward", "exponentialRamp", "linearRamp"]
  );
}

#[test]
fn a_level_eases_toward_its_target_the_same() {
  Fixture::tracked("audio-automation").check_close("easedToward", EASED_TOWARD_CASES, |args| {
    eased_toward(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].number(),
    )
    .into()
  });
}

#[test]
fn a_straight_ramp_runs_between_its_ends_the_same() {
  Fixture::tracked("audio-automation").check("linearRamp", LINEAR_RAMP_CASES, |args| {
    linear_ramp(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn an_exponential_ramp_runs_between_its_ends_the_same() {
  Fixture::tracked("audio-automation").check("exponentialRamp", EXPONENTIAL_RAMP_CASES, |args| {
    exponential_ramp(args[0].number(), args[1].number(), args[2].number()).into()
  });
}
