//! `world::rng` against `shared/rng.mjs`.

use fixture_support::{Fixture, JsValue};
use world::js_number::{to_int32, to_uint32};
use world::rng::{Mulberry32, hash_ints};

/// Cases in the `hashInts` group of `rng.json`, as `npm run fixtures` reports them.
const HASH_CASES: usize = 240;
/// Cases in the `mulberry32` group. Each is one seed and the numbers it gives.
const GENERATOR_CASES: usize = 35;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("rng").group_names(),
    ["hashInts", "mulberry32"]
  );
}

#[test]
fn hash_ints_mixes_any_number_of_values_to_the_same_hash() {
  Fixture::tracked("rng").check("hashInts", HASH_CASES, |args| {
    let values: Vec<i32> = args.iter().map(|value| to_int32(value.number())).collect();

    hash_ints(&values).into()
  });
}

#[test]
fn mulberry32_gives_the_same_sequence_from_the_same_seed() {
  Fixture::tracked("rng").check("mulberry32", GENERATOR_CASES, |args| {
    let mut generator = Mulberry32::new(to_uint32(args[0].number()));

    JsValue::List(
      (0..args[1].count())
        .map(|_| generator.next_f64().into())
        .collect(),
    )
  });
}
