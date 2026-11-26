//! `rules::interiors::smoke_puffs` against `renderer/interiors/smoke-puffs.js`. A puff's
//! place and size are compared within the one tolerance, since both call sine; how
//! solid the smoke looks is bit for bit.

use super::support::read_point;
use fixture_support::{Fixture, JsValue};
use rules::interiors::smoke_puffs::{LIFE, PUFFS, THICK, puff_at, smoke_opacity};

/// Cases in the `smokeOpacity` group of `interior-smoke.json`.
const OPACITY_CASES: usize = 6;
/// Cases in the `puffAt` group.
const PUFF_CASES: usize = 345;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("interior-smoke").group_names(),
    ["puffAt", "smokeOpacity"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("interior-smoke").extra("constants");

  assert_eq!(constants.field("PUFFS").count(), PUFFS);
  assert_eq!(constants.field("THICK").number().to_bits(), THICK.to_bits());
  assert_eq!(constants.field("LIFE").number().to_bits(), LIFE.to_bits());
}

#[test]
fn smoke_thins_with_the_fires_the_same() {
  Fixture::tracked("interior-smoke").check("smokeOpacity", OPACITY_CASES, |args| {
    smoke_opacity(args[0].number()).into()
  });
}

#[test]
fn a_puff_rises_leans_swells_and_thins_the_same() {
  Fixture::tracked("interior-smoke").check_close("puffAt", PUFF_CASES, |args| {
    let downwind = (args[5].field("x").number(), args[5].field("z").number());
    let puff = puff_at(
      read_point(&args[0]),
      args[1].number(),
      args[2].number(),
      args[3].number(),
      args[4].number(),
      downwind,
    );

    JsValue::object([
      ("x", puff.at.x.into()),
      ("y", puff.at.y.into()),
      ("z", puff.at.z.into()),
      ("size", puff.size.into()),
    ])
  });
}
