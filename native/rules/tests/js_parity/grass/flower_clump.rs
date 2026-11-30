//! `rules::grass::flower_clump_shape` against `renderer/grass/flower-clump-shape.js`.
//!
//! Each stem is placed, and each petal turned, by a sine and a cosine, which V8 and Rust
//! may round apart in the last place: with six petals a head, a few corners do, by a part
//! in ten thousand million million. So the stand is held within `Fixture::check_close`'s
//! tolerance, and everything else in it exactly.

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
  Fixture::tracked("flower-clump")
    .check_close("flowerClumpShape", 1, |_| shape(&flower_clump_shape()));
}
