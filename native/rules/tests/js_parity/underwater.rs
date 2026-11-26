//! `rules::underwater` against `renderer/underwater.js`.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::underwater::{
  SEA_TINT, UNDERWATER_COLOR, UNDERWATER_HAZE_FROM, UNDERWATER_SIGHT, sea_light, underwater_color,
  underwater_haze,
};

/// Cases in the `underwaterHaze` group of `underwater.json`, as `npm run fixtures` reports
/// them.
const HAZE_CASES: usize = 46;

/// A list of numbers as the JavaScript writes it.
fn list(numbers: &[f64]) -> JsValue {
  numbers.iter().copied().map(JsValue::from).collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("underwater").group_names(),
    ["underwaterHaze"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("underwater").extra("constants");

  assert_eq!(
    constants.field("UNDERWATER_COLOR").text(),
    hex_text(UNDERWATER_COLOR)
  );
  assert!(constants.field("SEA_TINT").same_as(&list(&SEA_TINT)));
  assert_eq!(
    UNDERWATER_HAZE_FROM.to_bits(),
    constants.field("UNDERWATER_HAZE_FROM").number().to_bits()
  );
  assert_eq!(
    UNDERWATER_SIGHT.to_bits(),
    constants.field("UNDERWATER_SIGHT").number().to_bits()
  );
  // Within the one tolerance: three.js turns the colour into linear light with a power.
  assert!(
    constants
      .field("underwaterLinear")
      .close_to(&list(&underwater_color(1.0)))
  );
}

#[test]
fn the_sea_hides_things_at_the_same_distances() {
  Fixture::tracked("underwater").check("underwaterHaze", HAZE_CASES, |args| {
    let haze = underwater_haze(args[0].number());

    JsValue::object([
      ("near", haze.near_meters.into()),
      ("far", haze.far_meters.into()),
    ])
  });
}

#[test]
fn the_sea_takes_the_red_out_of_the_light_and_dims_with_the_day() {
  assert_eq!(sea_light([1.0, 1.0, 1.0]), SEA_TINT);
  assert_eq!(sea_light([0.5, 0.25, 2.0]), [0.21, 0.2, 2.0]);

  let full = underwater_color(1.0);

  assert_eq!(underwater_color(0.5), full.map(|part| part * 0.5));
  assert!(
    full[2] > full[1] && full[1] > full[0],
    "{full:?} is not blue-green"
  );
}
