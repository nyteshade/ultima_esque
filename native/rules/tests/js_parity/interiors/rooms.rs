//! The plans of `rules::interiors::rooms` against those of `renderer/interiors/plans.js`:
//! every item in order, what it was made with, what it blocks and lights, its doors and
//! its people.
//!
//! Bit for bit, though torches and shelves are placed on their walls by a sine and a
//! cosine: over the four ways a wall faces the two languages agree to the last bit. If
//! another platform's math library breaks that, compare `plans` with `check_close`, as
//! `ring` is: the sanctum's pillars stand in a ring, at angles where they do not agree.
//! Whether each item was made by the same builder with the same arguments is compared
//! exactly in both.

use super::plan_support::{built_from, plan_of, plan_value};
use fixture_support::{Fixture, JsValue};

/// Plans in the `plans` group of `interior-rooms.json`.
const PLANS: usize = 93;
/// Plans in the `ring` group.
const RINGS: usize = 1;

/// Plans the place a fixture names, requires each of its items to be the one the
/// JavaScript plan's own builder call builds here (the plan data a model is made from,
/// colours and all), and gives the plan's facts.
fn planned(args: &[JsValue]) -> JsValue {
  let plan = plan_of(args);
  let calls = args[3].list();

  assert_eq!(plan.items.len(), calls.len(), "items in {:?}", &args[..3]);

  for (item, call) in plan.items.iter().zip(calls) {
    let made = built_from(call);
    // The ring's pillars are placed by a sine and a cosine, which the facts cover.
    let ring = args[0].text() == "sanctum" && call.list()[0].text() == "pillar";

    assert!(
      ring || *item == made,
      "{call:?} in {:?} is {item:?}",
      &args[..3]
    );
  }

  plan_value(&plan)
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("interior-rooms").group_names(),
    ["plans", "ring"]
  );
}

#[test]
fn every_place_is_planned_the_same() {
  Fixture::tracked("interior-rooms").check("plans", PLANS, planned);
}

#[test]
fn the_sanctum_is_planned_the_same_round_its_ring_of_pillars() {
  Fixture::tracked("interior-rooms").check_close("ring", RINGS, planned);
}
