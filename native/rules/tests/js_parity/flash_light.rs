//! `rules::atmosphere::flash_sky` against `renderer/weather/flash-light.js`.

use fixture_support::Fixture;
use rules::atmosphere::{CLEAR_NOON_LIGHT, FLASH_LIFT, flash_sky};

/// Cases in the `flashSky` group of `flash-light.json`, as `npm run fixtures` reports them.
const FLASH_SKY_CASES: usize = 331;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("flash-light").group_names(), ["flashSky"]);
}

#[test]
fn a_full_flash_takes_the_same_share_of_the_way_to_a_clear_noon() {
  let constants = Fixture::tracked("flash-light").extra("constants");

  assert_eq!(
    FLASH_LIFT.to_bits(),
    constants.field("FLASH_LIFT").number().to_bits()
  );
}

#[test]
fn a_clear_noon_is_as_bright_as_the_javascript_one() {
  let constants = Fixture::tracked("flash-light").extra("constants");

  assert_eq!(
    CLEAR_NOON_LIGHT.to_bits(),
    constants.field("CLEAR_NOON_LIGHT").number().to_bits()
  );
}

#[test]
fn a_flash_lifts_the_sky_by_the_same_share_in_every_light() {
  // Compared bit for bit: the rule is a product, a sum and a clamp, and `js_number::max`
  // keeps JavaScript's answers for a NaN and for a negative zero, so nothing here can
  // differ in the last place.
  Fixture::tracked("flash-light").check("flashSky", FLASH_SKY_CASES, |args| {
    flash_sky(args[0].number(), args[1].number(), args[2].number()).into()
  });
}
