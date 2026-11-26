//! `rules::interiors::dungeon::VerminRun` against
//! `renderer/interiors/dungeon/vermin-run.js`. Compared within the one tolerance: a bat
//! circles by sines and cosines, and a rat turns for home by an arctangent.

use super::support::boxed_yard;
use fixture_support::{Fixture, JsValue};
use rules::interiors::dungeon::VerminRun;
use world::js_number::to_uint32;
use world::rng::Mulberry32;

/// Scripted runs in the `runs` group of `dungeon-vermin.json`.
const RUNS: usize = 9;

/// A row of numbers.
fn row<const N: usize>(values: [f64; N]) -> JsValue {
  values.into_iter().map(JsValue::from).collect()
}

/// Plays a scripted run: the bats and rats as they start, and all of them every few
/// frames.
fn played(args: &[JsValue]) -> JsValue {
  let dens: Vec<(f64, f64)> = args[0]
    .list()
    .iter()
    .map(|den| (den.list()[0].number(), den.list()[1].number()))
    .collect();
  let blocked = boxed_yard(40.0, 40.0, &args[1]);
  let mut draw = Mulberry32::new(to_uint32(args[3].number()));
  let mut random = || draw.next_f64();
  let record_every = usize::try_from(args[5].count()).unwrap();
  let mut vermin = VerminRun::new(&dens, args[2].number());
  let first = JsValue::object([
    (
      "bats",
      vermin
        .bats()
        .iter()
        .map(|bat| row([bat.den.0, bat.den.1, bat.lane, bat.height, bat.pace, bat.at]))
        .collect(),
    ),
    (
      "rats",
      vermin
        .rats()
        .iter()
        .map(|rat| row([rat.den.0, rat.den.1, rat.x, rat.z, rat.turn, rat.rest]))
        .collect(),
    ),
  ]);
  let mut frames = Vec::new();

  for (frame, dt) in args[4].list().iter().enumerate() {
    vermin.update(dt.number(), &blocked, &mut random);

    if frame % record_every == 0 {
      frames.push(JsValue::object([
        (
          "bats",
          vermin
            .bats()
            .iter()
            .map(|bat| {
              let [x, y, z] = bat.position;

              row([x, y, z, bat.turn, bat.flap])
            })
            .collect(),
        ),
        (
          "rats",
          vermin
            .rats()
            .iter()
            .map(|rat| row([rat.x, rat.z, rat.turn, rat.rest]))
            .collect(),
        ),
      ]));
    }
  }

  JsValue::object([("first", first), ("frames", frames.into_iter().collect())])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("dungeon-vermin").group_names(), ["runs"]);
}

#[test]
fn bats_circle_and_rats_scurry_the_same() {
  Fixture::tracked("dungeon-vermin").check_close("runs", RUNS, played);
}
