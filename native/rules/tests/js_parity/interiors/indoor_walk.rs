//! `rules::interiors::IndoorStep` against `renderer/interiors/indoor-step.js`. Compared
//! within the one tolerance: the way the avatar walks is the camera's angle through a
//! sine and a cosine, and its heading an arctangent.

use super::support::boxed_yard;
use fixture_support::{Fixture, JsValue};
use rules::interiors::{IndoorStep, RUN_SPEED, WALK_SPEED};

/// Scripted runs in the `runs` group of `indoor-walk.json`.
const RUNS: usize = 3;

/// The avatar as `[x, z, heading, speed]`.
fn shown(step: &IndoorStep) -> JsValue {
  [step.x, step.z, step.heading(), step.speed()]
    .into_iter()
    .map(JsValue::from)
    .collect()
}

/// Plays a scripted run: the avatar before the first frame and after each.
fn played(args: &[JsValue]) -> JsValue {
  let blocked = boxed_yard(args[0].number(), args[1].number(), &args[2]);
  let mut step = IndoorStep::new();
  let mut walked = vec![shown(&step)];

  for frame in args[3].list() {
    let frame = frame.list();

    if !frame[5].is_missing() {
      step.move_to(frame[5].list()[0].number(), frame[5].list()[1].number());
    }

    step.update(
      frame[0].number(),
      (frame[1].number(), frame[2].number()),
      frame[3].boolean(),
      frame[4].number(),
      &blocked,
    );
    walked.push(shown(&step));
  }

  walked.into_iter().collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("indoor-walk").group_names(), ["runs"]);
}

#[test]
fn the_avatar_walks_and_runs_as_fast_indoors() {
  let constants = Fixture::tracked("indoor-walk").extra("constants");

  assert_eq!(
    constants.field("WALK_SPEED").number().to_bits(),
    WALK_SPEED.to_bits()
  );
  assert_eq!(
    constants.field("RUN_SPEED").number().to_bits(),
    RUN_SPEED.to_bits()
  );
}

#[test]
fn the_avatar_walks_slides_and_stops_the_same_indoors() {
  Fixture::tracked("indoor-walk").check_close("runs", RUNS, played);
}
