//! `rules::moon` against what `renderer/moon.js` paints.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::daylight::LUNAR_DAYS;
use rules::moon::MoonFace;

/// Cases in the `face` group of `moon.json`, as `npm run fixtures` reports them.
const FACE_CASES: usize = 134;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("moon").group_names(), ["face"]);
}

#[test]
fn the_picture_of_the_moon_has_the_size_colours_and_seas_of_the_browser_version() {
  let constants = Fixture::tracked("moon").extra("constants");
  let number = |name: &str| constants.field(name).number();
  let [red, green, blue] = MoonFace::SEA;

  assert_eq!(LUNAR_DAYS.to_bits(), number("LUNAR_DAYS").to_bits());
  assert_eq!(MoonFace::PICTURE_PIXELS.to_bits(), number("size").to_bits());
  assert_eq!(
    MoonFace::RADIUS_PIXELS.to_bits(),
    number("radius").to_bits()
  );
  assert_eq!(hex_text(MoonFace::LIT), constants.field("lit").text());
  assert_eq!(
    format!("rgba({red}, {green}, {blue}, {})", MoonFace::SEA_OPACITY),
    constants.field("sea").text()
  );

  // Each sea was painted as a circle at its share of the picture's size, in pixels.
  let painted: Vec<Vec<u64>> = constants
    .field("seas")
    .list()
    .iter()
    .map(|sea| {
      sea
        .list()
        .iter()
        .map(|part| part.number().to_bits())
        .collect()
    })
    .collect();
  let ported: Vec<Vec<u64>> = MoonFace::SEAS
    .iter()
    .map(|sea| {
      sea
        .iter()
        .map(|share| (share * MoonFace::PICTURE_PIXELS).to_bits())
        .collect()
    })
    .collect();

  assert_eq!(painted, ported);
}

#[test]
fn the_moons_face_is_lit_on_the_same_side_and_as_far_across_at_every_phase() {
  // Compared within the one tolerance: the terminator's width goes through cosine.
  Fixture::tracked("moon").check_close("face", FACE_CASES, |args| {
    let face = MoonFace::at(args[0].number());

    JsValue::object([
      ("limbOnTheLeft", face.limb_on_the_left.into()),
      ("terminatorHalfWidth", face.terminator_half_width.into()),
      ("terminatorByTheRight", face.terminator_by_the_right.into()),
    ])
  });
}

#[test]
fn the_moon_is_a_crescent_near_new_and_gibbous_near_full_waxing_and_waning() {
  assert!(MoonFace::at(0.1).is_crescent());
  assert!(!MoonFace::at(0.4).is_crescent());
  assert!(!MoonFace::at(0.6).is_crescent());
  assert!(MoonFace::at(0.9).is_crescent());
  assert!(!MoonFace::at(0.1).limb_on_the_left);
  assert!(MoonFace::at(0.9).limb_on_the_left);
}
