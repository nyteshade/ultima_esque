//! `rules::lighting` against `renderer/lighting.js`.

use fixture_support::{Fixture, JsValue};
use rules::color::Rgb;
use rules::lighting::{Lights, ShadowCover};

/// Cases in the `setLight` group of `lighting.json`, as `npm run fixtures` reports them.
const SET_LIGHT_CASES: usize = 420;
/// Cases in the `shadow` group.
const SHADOW_CASES: usize = 130;

/// Three numbers as the list JavaScript writes them in.
fn triple(values: Rgb) -> JsValue {
  values.into_iter().map(JsValue::from).collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("lighting").group_names(),
    ["setLight", "shadow"]
  );
}

#[test]
fn the_shadow_map_is_the_size_the_browser_version_makes_it() {
  let constants = Fixture::tracked("lighting").extra("constants");

  assert_eq!(
    ShadowCover::MAP_SIZE.to_bits(),
    constants.field("shadowMapSize").number().to_bits()
  );
}

#[test]
fn set_light_gives_the_sun_and_the_sky_the_same_colours_and_strengths() {
  // Compared within the one tolerance: the sky's colours come through `Math.pow`.
  Fixture::tracked("lighting").check_close("setLight", SET_LIGHT_CASES, |args| {
    let lights = Lights::set(
      [args[0].number(), args[1].number(), args[2].number()],
      args[3].number(),
      args[4].number(),
    );

    JsValue::object([
      ("sunColor", triple(lights.sun_color)),
      ("sunIntensity", lights.sun_intensity.into()),
      ("skyColor", triple(lights.sky_color)),
      ("groundColor", triple(lights.ground_color)),
      ("skyIntensity", lights.sky_intensity.into()),
    ])
  });
}

#[test]
fn the_strengths_of_the_lights_are_bit_for_bit() {
  // The two answers that are plain arithmetic, at a few levels worked out by hand.
  let strengths = |lights: &Lights| [lights.sun_intensity, lights.sky_intensity];

  for (sun_level, sky_level) in [(0.0, 0.0), (1.0, 1.0), (0.36, 1.08), (0.5, 4.0)] {
    let lights = Lights::set([1.0; 3], sun_level, sky_level);

    assert_eq!(
      strengths(&lights).map(f64::to_bits),
      [3.4 * sun_level, sky_level * 1.3].map(f64::to_bits)
    );
  }
}

#[test]
fn the_shadowed_square_grows_with_the_zoom_bit_for_bit() {
  Fixture::tracked("lighting").check("shadow", SHADOW_CASES, |args| {
    let cover = ShadowCover::around(args[0].number());
    let half = cover.half_meters;

    JsValue::object([
      ("half", half.into()),
      (
        "square",
        [-half, half, -half, half]
          .into_iter()
          .map(JsValue::from)
          .collect(),
      ),
      ("near", cover.near_meters.into()),
      ("far", cover.far_meters.into()),
      ("normalBias", cover.normal_bias_meters.into()),
    ])
  });
}
