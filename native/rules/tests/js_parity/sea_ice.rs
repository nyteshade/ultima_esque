//! `rules::sea_ice` against `renderer/sea-ice.js`.

use fixture_support::{Fixture, JsValue};
use rules::sea_ice::{
  FLOE_EDGES, FLOE_SPANS, FLOE_WEIGHTS, ICE_FROM, ICE_FULL, floe_pattern, floe_spans, ice_cover,
  sea_ice_at,
};

/// Cases in the `floePattern` group of `sea-ice.json`, as `npm run fixtures` reports them.
const FLOE_PATTERN_CASES: usize = 373;
/// Cases in the `floeSpans` group.
const FLOE_SPANS_CASES: usize = 18;
/// Cases in the `iceCover` group.
const ICE_COVER_CASES: usize = 400;
/// Cases in the `seaIceAt` group.
const SEA_ICE_AT_CASES: usize = 2620;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("sea-ice").group_names(),
    ["floePattern", "floeSpans", "iceCover", "seaIceAt"]
  );
}

#[test]
fn the_constants_the_shader_repeats_are_the_javascript_ones() {
  let constants = Fixture::tracked("sea-ice").extra("constants");
  let pair = |name: &str| -> Vec<u64> {
    constants
      .field(name)
      .list()
      .iter()
      .map(|value| value.number().to_bits())
      .collect()
  };
  let bits = |values: [f64; 2]| values.map(f64::to_bits).to_vec();

  assert_eq!(
    ICE_FROM.to_bits(),
    constants.field("ICE_FROM").number().to_bits()
  );
  assert_eq!(
    ICE_FULL.to_bits(),
    constants.field("ICE_FULL").number().to_bits()
  );
  assert_eq!(bits(FLOE_SPANS), pair("FLOE_SPANS"));
  assert_eq!(bits(FLOE_WEIGHTS), pair("FLOE_WEIGHTS"));
  assert_eq!(bits(FLOE_EDGES), pair("FLOE_EDGES"));
}

#[test]
fn floe_pattern_paints_the_same_map() {
  Fixture::tracked("sea-ice").check("floePattern", FLOE_PATTERN_CASES, |args| {
    floe_pattern(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn sea_ice_at_freezes_the_same_sea_and_breaks_the_same_floes() {
  Fixture::tracked("sea-ice").check("seaIceAt", SEA_ICE_AT_CASES, |args: &[JsValue]| {
    sea_ice_at(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].number(),
    )
    .into()
  });
}

#[test]
fn floe_spans_fits_both_patterns_to_the_map() {
  Fixture::tracked("sea-ice").check("floeSpans", FLOE_SPANS_CASES, |args| {
    floe_spans(args[0].number())
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn ice_cover_freezes_the_same_latitudes() {
  Fixture::tracked("sea-ice").check("iceCover", ICE_COVER_CASES, |args| {
    ice_cover(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_floe_is_the_same_floe_a_whole_map_further_on() {
  // Adding a whole map to a coordinate rounds it, so two answers may differ in their last
  // places at a floe's soft edge and nowhere else.
  let (width, depth) = (5120.0, 3840.0);
  let mut edges = 0;

  for step in 0..374 {
    let x = f64::from(step) * 13.7;

    for share in [0.012, 0.03, 0.04, 0.05, 0.955, 0.985] {
      let z = share * depth;
      let here = sea_ice_at(x, z, width, depth);
      let east = sea_ice_at(x + width, z, width, depth);
      let far = sea_ice_at(x - 3.0 * width, z + 2.0 * depth, width, depth);

      edges += u32::from(here > 0.0 && here < 1.0);
      assert!(
        (east - here).abs() < 1e-6,
        "ice at {x}, {z}: {here} and {east}"
      );
      assert!(
        (far - here).abs() < 1e-6,
        "ice at {x}, {z}: {here} and {far}"
      );
    }
  }

  assert!(edges > 40, "only {edges} points lie on a floe's edge");
}
