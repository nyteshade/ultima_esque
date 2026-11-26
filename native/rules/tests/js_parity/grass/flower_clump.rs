//! `rules::grass::flower_clump_shape` against `renderer/grass/flower-clump-shape.js`.
//!
//! Each stem is placed by a sine and a cosine. Every corner in this fixture has
//! JavaScript's bits and is held to them; if another platform's sine differs in the last
//! place, the remedy is `Fixture::check_close`.

use super::blade_clump::shape;
use fixture_support::Fixture;
use rules::grass::{FLOWER_SEED, FLOWERS, flower_clump_shape};

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("flower-clump").group_names(),
    ["flowerClumpShape"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("flower-clump").extra("constants");

  assert_eq!(constants.field("FLOWERS").count(), FLOWERS);
  assert_eq!(constants.field("FLOWER_SEED").count(), FLOWER_SEED);
}

#[test]
fn every_stem_stands_and_every_head_opens_the_same() {
  Fixture::tracked("flower-clump").check("flowerClumpShape", 1, |_| shape(&flower_clump_shape()));
}
