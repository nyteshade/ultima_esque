//! `world::wrap` against `shared/wrap.mjs`.

use fixture_support::Fixture;
use world::wrap::{nearest_copy, nearest_wrapped_delta, wrap_coord, wrap_index};

/// Cases in the `wrapIndex` group of `wrap.json`, as `npm run fixtures` reports them.
const WRAP_INDEX_CASES: usize = 312;
/// Cases in the `wrapCoord` group.
const WRAP_COORD_CASES: usize = 741;
/// Cases in the `nearestWrappedDelta` group.
const NEAREST_DELTA_CASES: usize = 125;
/// Cases in the `nearestCopy` group.
const NEAREST_COPY_CASES: usize = 146;
/// How many drawn coordinates the range sweep wraps.
const SWEPT_COORDS: usize = 200_000;
/// Periods the sweep wraps by: four that are not whole numbers, and two that are.
const SWEPT_PERIODS: [f64; 6] = [0.1, 1.1, 2.5, 3.0, 7.3, 512.0];
/// The sweep's values reach up to ten to one less than this power times the period.
const SWEPT_DECADES: usize = 9;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("wrap").group_names(),
    [
      "nearestCopy",
      "nearestWrappedDelta",
      "wrapCoord",
      "wrapIndex"
    ]
  );
}

#[test]
fn wrap_index_stays_inside_the_map_on_both_sides_of_zero() {
  Fixture::tracked("wrap").check("wrapIndex", WRAP_INDEX_CASES, |args| {
    wrap_index(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn wrap_coord_answers_as_javascript_does_for_whole_periods_and_others() {
  Fixture::tracked("wrap").check("wrapCoord", WRAP_COORD_CASES, |args| {
    wrap_coord(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn wrap_coord_never_leaves_the_map_whatever_the_period() {
  // The quotient of each rounds up to a whole number, so taking that many periods off
  // overshoots: the old arithmetic answered a hair below zero.
  for (value, size) in [
    (-127.700_000_000_000_02, 0.1),
    (-180_224.000_000_000_03, 1.1),
  ] {
    let wrapped = wrap_coord(value, size);

    assert!(
      (0.0..size).contains(&wrapped),
      "wrap_coord({value}, {size}) is {wrapped}"
    );
  }

  // A plain multiplicative generator, so the sweep is the same every run.
  let mut state: u64 = 12_345;
  let mut swept = 0;

  for turn in 0..SWEPT_COORDS {
    state = state
      .wrapping_mul(6_364_136_223_846_793_005)
      .wrapping_add(1);

    let share = f64::from(u32::try_from(state >> 32).unwrap()) / f64::from(u32::MAX) - 0.5;
    let size = SWEPT_PERIODS[turn % SWEPT_PERIODS.len()];
    let value = share * size * 10_f64.powi(i32::try_from(turn % SWEPT_DECADES).unwrap());
    let wrapped = wrap_coord(value, size);

    assert!(
      (0.0..size).contains(&wrapped) && wrapped.is_sign_positive(),
      "wrap_coord({value}, {size}) is {wrapped}"
    );
    swept += 1;
  }

  assert_eq!(swept, SWEPT_COORDS);
  assert!(wrap_coord(-0.0, 256.0).is_sign_positive());
  assert!(wrap_coord(-256.0, 256.0).is_sign_positive());
}

#[test]
fn wrap_coord_has_no_answer_without_a_number_or_without_a_period() {
  let refused = [
    (f64::NAN, 3.0),
    (f64::INFINITY, 3.0),
    (1.0, 0.0),
    (1.0, -3.0),
    (1.0, f64::NAN),
  ];

  for (value, size) in refused {
    assert!(
      wrap_coord(value, size).is_nan(),
      "wrap_coord({value}, {size})"
    );
  }
}

#[test]
fn nearest_wrapped_delta_picks_the_nearest_copy() {
  Fixture::tracked("wrap").check("nearestWrappedDelta", NEAREST_DELTA_CASES, |args| {
    nearest_wrapped_delta(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn nearest_copy_follows_the_focus_over_the_seam_and_moves_nothing_already_near() {
  Fixture::tracked("wrap").check("nearestCopy", NEAREST_COPY_CASES, |args| {
    nearest_copy(args[0].number(), args[1].number(), args[2].number()).into()
  });
}
