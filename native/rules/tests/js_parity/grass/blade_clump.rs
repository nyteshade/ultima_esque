//! `rules::grass::blade_clump_shape` against `renderer/grass/blade-clump-shape.js`.
//!
//! Each blade is turned by a sine and a cosine, which V8 and Rust may round apart in the
//! last place: with fourteen blades one corner's place does, by a part in ten thousand
//! million million. So the clump is held within `Fixture::check_close`'s tolerance, and
//! everything else in it exactly.

use fixture_support::{Fixture, JsValue};
use rules::grass::{
  BLADE_HEIGHT, BLADE_SEED, BLADE_WIDTH, BLADES, ClumpShape, NUMBERS_PER_CORNER, blade_clump_shape,
};

/// A clump as the object the JavaScript gives.
pub(super) fn shape(clump: &ClumpShape) -> JsValue {
  let numbers = |list: &[f64]| list.iter().copied().map(JsValue::from).collect();

  JsValue::object([
    ("positions", numbers(&clump.positions)),
    ("colors", numbers(&clump.colors)),
  ])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("blade-clump").group_names(),
    ["bladeClumpShape"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("blade-clump").extra("constants");

  assert_eq!(constants.field("BLADES").count(), BLADES);
  assert_eq!(constants.field("BLADE_SEED").count(), BLADE_SEED);
  assert_eq!(
    usize::try_from(constants.field("NUMBERS_PER_CORNER").count()).unwrap(),
    NUMBERS_PER_CORNER
  );

  for (name, value) in [("BLADE_HEIGHT", BLADE_HEIGHT), ("BLADE_WIDTH", BLADE_WIDTH)] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn every_blade_is_rooted_leans_and_tapers_the_same() {
  Fixture::tracked("blade-clump").check_close(
    "bladeClumpShape",
    1,
    |_| shape(&blade_clump_shape()),
  );
}
