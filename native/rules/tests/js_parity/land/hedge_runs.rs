//! `rules::hedge_runs` against `renderer/hedge-runs.js`, over the made-up world. Bit for
//! bit.

use super::land_values::{chunk, cut, named, without_terrain};
use crate::support::MadeUpWorld;
use fixture_support::{Fixture, JsValue};
use rules::hedge_runs::{HedgeRun, hedge_runs};
use world::Manifest;

/// Cases in the `hedgeRuns` group of `hedge-runs.json`.
const HEDGE_RUNS_CASES: usize = 86;
/// Cases in the `hedgesWithoutFarmland` group.
const WITHOUT_FARMLAND_CASES: usize = 9;

/// Side of a chunk, in tiles, that the fixture cuts the world without farmland into.
const CHUNK_TILES: u32 = 8;

/// One stretch of hedge as hedge-runs.js lists it.
fn run(run: &HedgeRun) -> JsValue {
  named(vec![
    ("x", run.x.into()),
    ("y", run.y.into()),
    ("z", run.z.into()),
    ("turn", run.turn.into()),
    ("length", run.length.into()),
    ("tall", run.tall.into()),
    ("thick", run.thick.into()),
    ("shade", run.shade.into()),
  ])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("hedge-runs").group_names(),
    ["hedgeRuns", "hedgesWithoutFarmland"]
  );
}

#[test]
fn hedge_runs_lists_the_same_stretches_as_tall_and_as_dark() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("hedge-runs").check("hedgeRuns", HEDGE_RUNS_CASES, |args| {
    let manifest = cut(&world.manifest, &args[0], &args[1]);

    hedge_runs(&manifest, &sampler, chunk(&args[2]), chunk(&args[3]))
      .iter()
      .map(run)
      .collect()
  });
}

#[test]
fn hedge_runs_finds_none_where_the_catalog_has_no_farmland() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let manifest = Manifest {
    chunk_tiles: CHUNK_TILES,
    ..without_terrain(&world.manifest, "farmland")
  };

  Fixture::tracked("hedge-runs").check("hedgesWithoutFarmland", WITHOUT_FARMLAND_CASES, |args| {
    hedge_runs(&manifest, &sampler, chunk(&args[0]), chunk(&args[1]))
      .iter()
      .map(run)
      .collect()
  });
}
