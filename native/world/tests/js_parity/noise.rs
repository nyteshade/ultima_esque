//! `world::noise` against `shared/noise.mjs`.

use fixture_support::Fixture;
use world::noise::{fbm, smoothstep, value_noise};

/// Cases in the `valueNoise` group of `noise.json`, as `npm run fixtures` reports them.
const VALUE_NOISE_CASES: usize = 413;
/// Cases in the `fbm` group.
const FBM_CASES: usize = 233;
/// Cases in the `smoothstep` group.
const SMOOTHSTEP_CASES: usize = 152;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("noise").group_names(),
    ["fbm", "smoothstep", "valueNoise"]
  );
}

#[test]
fn value_noise_repeats_at_its_period_and_matches_between_lattice_points() {
  Fixture::tracked("noise").check("valueNoise", VALUE_NOISE_CASES, |args| {
    value_noise(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].number(),
    )
    .into()
  });
}

#[test]
fn fbm_sums_its_octaves_in_the_same_order() {
  Fixture::tracked("noise").check("fbm", FBM_CASES, |args| {
    fbm(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].count(),
      args[4].number(),
    )
    .into()
  });
}

#[test]
fn smoothstep_clamps_as_javascript_does() {
  Fixture::tracked("noise").check("smoothstep", SMOOTHSTEP_CASES, |args| {
    smoothstep(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn fbm_of_no_octaves_is_flat() {
  assert_eq!(fbm(0.37, 0.001, 4.0, 0, 7.0).to_bits(), 0.0_f64.to_bits());
  assert_eq!(fbm(-2.5, 1e6, 64.0, 0, 1337.0).to_bits(), 0.0_f64.to_bits());
}

#[test]
fn smoothstep_between_edges_that_coincide_is_a_plain_step() {
  assert_eq!(smoothstep(3.0, 3.0, 2.0).to_bits(), 0.0_f64.to_bits());
  assert_eq!(smoothstep(3.0, 3.0, 3.0).to_bits(), 1.0_f64.to_bits());
  assert_eq!(smoothstep(3.0, 3.0, 4.0).to_bits(), 1.0_f64.to_bits());
  assert!(smoothstep(3.0, 3.0, f64::NAN).is_nan());
}
