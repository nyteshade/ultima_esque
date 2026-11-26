//! `rules::sky` against `renderer/sky.js`.

use fixture_support::{Fixture, JsValue};
use rules::color::{Rgb, hex_text, hsl_to_linear, srgb_to_linear};
use rules::daylight::Daylight;
use rules::sky::sky_shape::{
  BAND_CENTER, BAND_HEIGHT, BAND_RADIUS, BODY_DISTANCE, DISC_COLOR, DISC_RADIUS, GLOW_RADIUS,
  GLOW_STOPS, HAZE_STOPS, MOON_SIDE, NIGHT_HORIZON, NIGHT_HORIZON_AT, NIGHT_ZENITH, RADIUS_METERS,
  STAR_PICTURE_HEIGHT, STAR_PICTURE_WIDTH,
};
use rules::sky::{HORIZON, OVERCAST, STAR_COUNT, SkyLook, dome_color, star_field};
use world::js_number::fround;

/// Cases in the `look` group of `sky.json`, as `npm run fixtures` reports them.
const LOOK_CASES: usize = 588;
/// Cases in the `dome` group: one vertex of each ring of the dome at or above the horizon.
const DOME_CASES: usize = 14;
/// Cases in each of the `stars` and `starColor` groups: one star in eight, and thirty-two
/// at each end of the list.
const STAR_CASES: usize = 706;

/// Three numbers as the list JavaScript writes them in.
fn triple(values: Rgb) -> JsValue {
  values.into_iter().map(JsValue::from).collect()
}

/// Pairs of numbers as bit patterns, for comparing lists of stops exactly.
fn stop_bits(stops: &[[f64; 2]]) -> Vec<Vec<u64>> {
  stops
    .iter()
    .map(|stop| stop.iter().map(|part| part.to_bits()).collect())
    .collect()
}

/// A list of pairs from the fixture as bit patterns.
fn fixture_stop_bits(stops: &JsValue) -> Vec<Vec<u64>> {
  stops
    .list()
    .iter()
    .map(|stop| {
      stop
        .list()
        .iter()
        .map(|part| part.number().to_bits())
        .collect()
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("sky").group_names(),
    ["dome", "look", "starColor", "stars"]
  );
}

#[test]
fn the_parts_of_the_sky_have_the_sizes_and_fades_of_the_browser_version() {
  let constants = Fixture::tracked("sky").extra("constants");
  let number = |name: &str| constants.field(name).number();
  let same = |ported: f64, name: &str| {
    assert_eq!(ported.to_bits(), number(name).to_bits(), "{name}");
  };

  same(RADIUS_METERS, "radius");
  same(DISC_RADIUS, "discRadius");
  same(GLOW_RADIUS, "glowRadius");
  same(MOON_SIDE, "moonSide");
  same(BAND_RADIUS, "bandRadius");
  same(BAND_HEIGHT, "bandHeight");
  same(BAND_CENTER, "bandCenter");
  // The body's distance was read back as the length of a vector, which loses a place.
  assert!((BODY_DISTANCE - number("bodyDistance")).abs() < 1e-12);
  assert_eq!(hex_text(HORIZON), constants.field("HORIZON_COLOR").text());
  assert_eq!(hex_text(OVERCAST), constants.field("OVERCAST_COLOR").text());
  assert_eq!(
    srgb_to_linear(DISC_COLOR).map(f64::to_bits).to_vec(),
    constants
      .field("discColor")
      .list()
      .iter()
      .map(|channel| channel.number().to_bits())
      .collect::<Vec<_>>()
  );
  assert_eq!(
    stop_bits(&GLOW_STOPS),
    fixture_stop_bits(constants.field("glowStops"))
  );
  assert_eq!(
    stop_bits(&HAZE_STOPS),
    fixture_stop_bits(constants.field("hazeStops"))
  );

  let picture = constants.field("starCanvas").list();

  assert_eq!(STAR_PICTURE_WIDTH.to_bits(), picture[0].number().to_bits());
  assert_eq!(STAR_PICTURE_HEIGHT.to_bits(), picture[1].number().to_bits());

  let night: Vec<(u64, String)> = constants
    .field("nightStops")
    .list()
    .iter()
    .map(|stop| {
      (
        stop.list()[0].number().to_bits(),
        stop.list()[1].text().to_owned(),
      )
    })
    .collect();

  assert_eq!(
    night,
    [
      (0.0_f64.to_bits(), hex_text(NIGHT_ZENITH)),
      (NIGHT_HORIZON_AT.to_bits(), hex_text(NIGHT_HORIZON)),
      (1.0_f64.to_bits(), hex_text(NIGHT_HORIZON)),
    ]
  );
}

#[test]
fn the_sky_shows_the_same_at_every_hour_under_every_cloud() {
  // Compared within the one tolerance: the light comes from `Daylight::at`.
  Fixture::tracked("sky").check_close("look", LOOK_CASES, |args| {
    let light = Daylight::at(args[0].number(), args[1].number());
    // The fixture hands the sky the horizon's own colour as its haze.
    let look = SkyLook::of(&light, args[2].number(), light.horizon);

    JsValue::object([
      ("domeTint", triple(look.dome_tint)),
      ("starOpacity", look.star_opacity.into()),
      ("starsVisible", look.stars_visible.into()),
      ("bandColor", triple(look.band_color)),
      ("bandInFront", look.band_in_front.into()),
      ("veilOpacity", look.veil_opacity.into()),
      ("veilColor", triple(look.veil_color)),
      ("veilVisible", look.veil_visible.into()),
      ("sunVisible", look.sun_visible.into()),
      ("sunAt", triple(look.sun_at)),
      ("glowColor", triple(look.glow_color)),
      ("glowOpacity", look.glow_opacity.into()),
      ("moonVisible", look.moon_visible.into()),
      ("moonAt", triple(look.moon_at)),
    ])
  });
}

#[test]
fn the_dome_is_the_same_blue_at_every_height() {
  // The browser version keeps the dome's colours as single-precision floats, so the
  // port's answer is rounded the same way before the two are compared.
  Fixture::tracked("sky").check_close("dome", DOME_CASES, |args| {
    triple(dome_color(args[0].number()).map(|channel| f64::from(fround(channel))))
  });
}

#[test]
fn the_same_stars_are_in_the_same_places() {
  let fixture = Fixture::tracked("sky");
  let stars = star_field();

  assert_eq!(stars.len(), STAR_COUNT);
  assert_eq!(
    f64::from(u32::try_from(STAR_COUNT).unwrap()).to_bits(),
    fixture
      .extra("constants")
      .field("starCount")
      .number()
      .to_bits()
  );

  // Compared within the one tolerance: a star's height goes through sine or arccosine.
  // Every star draws from the one generator in turn, so the last star being right means
  // every star before it drew the same numbers.
  fixture.check_close("stars", STAR_CASES, |args| {
    let star = stars[usize::try_from(args[0].count()).unwrap()];

    JsValue::object([
      ("x", star.x.into()),
      ("y", star.y.into()),
      ("size", star.size.into()),
      ("hue", star.hue.into()),
      ("saturation", star.saturation.into()),
      ("lightness", star.lightness.into()),
      ("opacity", star.opacity.into()),
    ])
  });
}

#[test]
fn a_stars_colour_is_the_one_three_js_makes_of_its_hue_and_lightness() {
  let saturation = Fixture::tracked("sky")
    .extra("constants")
    .field("starSaturation")
    .number();

  Fixture::tracked("sky").check_close("starColor", STAR_CASES, |args| {
    triple(hsl_to_linear(
      args[0].number() / 360.0,
      saturation,
      args[1].number() / 100.0,
    ))
  });
}

#[test]
fn every_star_is_above_the_horizon_or_in_the_band_and_points_a_unit_way() {
  for star in star_field() {
    let [east, up, south] = star.direction();
    let length = (east * east + up * up + south * south).sqrt();

    assert!((length - 1.0).abs() < 1e-12, "{star:?}");
    assert!(up >= -1e-12, "{star:?} is below the horizon");
    assert_eq!(
      star.color(),
      hsl_to_linear(star.hue / 360.0, 0.4, star.lightness / 100.0)
    );
  }
}
