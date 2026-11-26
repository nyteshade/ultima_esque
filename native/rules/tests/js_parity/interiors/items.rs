//! The builders of `rules::interiors::furnishing` against those of
//! `renderer/interiors/furniture.js` and `yard-items.js`: what each item blocks, lights
//! and leads to. Bit for bit, except what hangs on a wall, which is placed by a sine and
//! a cosine and compared within the one tolerance.

use super::plan_support::{built_from, item_value};
use fixture_support::{Fixture, JsValue};

/// Cases in the `placed` group of `interior-items.json`.
const PLACED_CASES: usize = 395;
/// Cases in the `onWalls` group.
const ON_WALLS_CASES: usize = 90;
/// Cases in the `buildings` group.
const BUILDINGS_CASES: usize = 138;

/// The facts of the item a recorded call makes. The colour the call chose for it, or
/// left to the builder, has to be among the colours the JavaScript painted it, which the
/// fixture holds beside the call. Paving is left out: each stone is painted a shade of
/// its colour, so the colour itself is on none of them.
fn facts(args: &[JsValue]) -> JsValue {
  let item = built_from(&args.iter().cloned().collect());
  let painted: Vec<&str> = args[2].list().iter().map(JsValue::text).collect();

  if let Some(tint) = item.made.tint().filter(|_| item.made.kind() != "paving") {
    assert!(
      painted.contains(&tint),
      "{:?} is painted {painted:?}, not {tint}",
      &args[..2]
    );
  }

  item_value(&item)
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("interior-items").group_names(),
    ["buildings", "onWalls", "placed"]
  );
}

#[test]
fn everything_placed_blocks_and_lights_the_same() {
  Fixture::tracked("interior-items").check("placed", PLACED_CASES, facts);
}

#[test]
fn torches_and_shelves_hang_on_a_wall_the_same() {
  Fixture::tracked("interior-items").check_close("onWalls", ON_WALLS_CASES, facts);
}

#[test]
fn a_building_stands_smokes_and_opens_the_same() {
  Fixture::tracked("interior-items").check("buildings", BUILDINGS_CASES, facts);
}
