//! `rules::weather`'s aurora against `renderer/weather/aurora-curtains.js`.
//!
//! How bright it is goes through `Math.pow`, and its curtains' places, folds and glow
//! through `Math.sin` and `Math.cos`: those are compared within the one tolerance. The
//! rays' brightnesses are sums of draws, bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::weather::{
  AURORA_FROM_LATITUDE, AURORA_FULL_FROM_LATITUDE, AURORA_SHOWS_FROM, CURTAIN_HEIGHT,
  CURTAIN_LENGTH, CURTAIN_STRIPS, CURTAINS, RAY_SLIDE, RAY_STOPS, RAY_TEXELS, RAYS,
  aurora_strength, curtain_fold, curtain_glow, curtain_place, ray_glows,
};

/// Cases in the `auroraStrength` group of `weather-aurora.json`.
const STRENGTH_CASES: usize = 750;
/// Cases in the `rayGlows` group.
const RAY_GLOWS_CASES: usize = 1;
/// Cases in the `curtainFold` group.
const FOLD_CASES: usize = 255;
/// Cases in the `curtainPlace` group.
const PLACE_CASES: usize = 3;
/// Cases in the `curtainGlow` group.
const GLOW_CASES: usize = 505;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-aurora").group_names(),
    [
      "auroraStrength",
      "curtainFold",
      "curtainGlow",
      "curtainPlace",
      "rayGlows"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-aurora").extra("constants");

  for (name, value) in [
    ("AURORA_FROM_LATITUDE", AURORA_FROM_LATITUDE),
    ("AURORA_FULL_FROM_LATITUDE", AURORA_FULL_FROM_LATITUDE),
    ("AURORA_SHOWS_FROM", AURORA_SHOWS_FROM),
    ("CURTAIN_HEIGHT", CURTAIN_HEIGHT),
    ("CURTAIN_LENGTH", CURTAIN_LENGTH),
    ("RAY_SLIDE", RAY_SLIDE),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }

  assert_eq!(constants.field("CURTAIN_STRIPS").count(), CURTAIN_STRIPS);
  assert_eq!(constants.field("RAYS").count(), RAYS);
  assert_eq!(constants.field("RAY_TEXELS").count(), RAY_TEXELS);

  let stops: Vec<[u64; 2]> = constants
    .field("RAY_STOPS")
    .list()
    .iter()
    .map(|stop| [0, 1].map(|part| stop.list()[part].number().to_bits()))
    .collect();

  assert_eq!(stops, RAY_STOPS.map(|stop| stop.map(f64::to_bits)));

  let curtains = constants.field("CURTAINS").list();

  assert_eq!(curtains.len(), CURTAINS.len());

  for (listed, curtain) in curtains.iter().zip(CURTAINS) {
    assert_eq!(listed.field("color").text(), hex_text(curtain.color));
    assert_eq!(
      ["turn", "far", "lift"].map(|part| listed.field(part).number().to_bits()),
      [curtain.turn, curtain.far, curtain.lift].map(f64::to_bits)
    );
  }
}

#[test]
fn the_aurora_shows_when_and_as_bright() {
  Fixture::tracked("weather-aurora").check_close("auroraStrength", STRENGTH_CASES, |args| {
    aurora_strength(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].boolean(),
    )
    .into()
  });
}

#[test]
fn the_rays_of_the_curtain_are_as_bright() {
  Fixture::tracked("weather-aurora").check("rayGlows", RAY_GLOWS_CASES, |_| {
    ray_glows().into_iter().map(JsValue::from).collect()
  });
}

#[test]
fn a_curtain_folds_the_same() {
  Fixture::tracked("weather-aurora").check_close("curtainFold", FOLD_CASES, |args| {
    curtain_fold(args[0].number(), args[1].count()).into()
  });
}

#[test]
fn a_curtain_hangs_in_the_same_place() {
  Fixture::tracked("weather-aurora").check_close("curtainPlace", PLACE_CASES, |args| {
    let place = curtain_place(&CURTAINS[usize::try_from(args[0].count()).unwrap()]);

    JsValue::object([
      ("x", place.x.into()),
      ("y", place.y.into()),
      ("z", place.z.into()),
      ("turn", place.turn.into()),
    ])
  });
}

#[test]
fn a_curtain_brightens_and_fades_the_same_and_never_below_nothing() {
  Fixture::tracked("weather-aurora").check_close("curtainGlow", GLOW_CASES, |args| {
    curtain_glow(args[0].number(), args[1].number(), args[2].count()).into()
  });
}
