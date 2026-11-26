//! `rules::falling_leaves` against `renderer/leaf-fall.js`.
//!
//! A leaf drops and sideslips by sines and a cosine of how far it has turned, frame after
//! frame, so every walk is compared within the one tolerance of `Fixture::check_close`.

use super::plane::{plane, whole};
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::falling_leaves::{
  FallingLeaves, LEAF_AWAY, LEAF_COUNT, LEAF_REACH, LEAF_ROUGHNESS, LEAF_SHADES, LEAF_SIZE, WOODED,
};
use world::rng::Mulberry32;

/// Scripted walks in the `walks` group of `falling-leaves.json`, and in `steady`.
const WALKS: usize = 3;
/// See [`WALKS`].
const STEADY_WALKS: usize = 3;

/// Plays a scripted walk of the fixture and gives the leaves after each recorded frame:
/// with `every_leaf`, every leaf as `[x, y, z, pitch, yaw, roll]`; without, those in sight
/// with their number first.
fn played(args: &[JsValue], every_leaf: bool) -> JsValue {
  let mut generator = Mulberry32::new(args[0].count());
  let mut random = || generator.next_f64();
  let ground_at = plane(&args[1]);
  let downwind = args[2].list();
  let record_every = usize::try_from(args[3].count()).unwrap();
  let map = args[5].list();
  let mut leaves = FallingLeaves::new(
    [downwind[0].number(), downwind[1].number()],
    [map[0].number(), map[1].number()],
  );
  let mut recorded = Vec::new();

  for (frame, step) in args[4].list().iter().enumerate() {
    let step = step.list();
    let shown = leaves.step(
      step[0].number(),
      [step[1].number(), step[2].number()],
      step[3].text(),
      step[4].number(),
      &ground_at,
      &mut random,
    );

    if frame % record_every == 0 {
      recorded.push(
        shown
          .into_iter()
          .enumerate()
          .filter(|(_, leaf)| every_leaf || leaf.y != LEAF_AWAY)
          .map(|(index, leaf)| {
            let turned = [leaf.x, leaf.y, leaf.z, leaf.pitch, leaf.yaw, leaf.roll];

            (!every_leaf)
              .then(|| whole(index))
              .into_iter()
              .chain(turned.map(JsValue::from))
              .collect()
          })
          .collect::<JsValue>(),
      );
    }
  }

  recorded.into_iter().collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("falling-leaves").group_names(),
    ["everyLeaf", "steady", "walks"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("falling-leaves").extra("constants");
  let texts = |name: &str| -> Vec<String> {
    constants
      .field(name)
      .list()
      .iter()
      .map(|text| text.text().to_owned())
      .collect()
  };
  let size = constants.field("LEAF_SIZE").list();

  assert_eq!(texts("WOODED"), WOODED);
  assert_eq!(texts("LEAF_SHADES"), LEAF_SHADES.map(hex_text));
  assert_eq!(
    usize::try_from(constants.field("LEAF_COUNT").count()).unwrap(),
    LEAF_COUNT
  );

  for (name, value, listed) in [
    ("LEAF_REACH", LEAF_REACH, constants.field("LEAF_REACH")),
    (
      "LEAF_ROUGHNESS",
      LEAF_ROUGHNESS,
      constants.field("LEAF_ROUGHNESS"),
    ),
    ("LEAF_AWAY", LEAF_AWAY, constants.field("LEAF_AWAY")),
    ("LEAF_SIZE[0]", LEAF_SIZE[0], &size[0]),
    ("LEAF_SIZE[1]", LEAF_SIZE[1], &size[1]),
  ] {
    assert_eq!(value.to_bits(), listed.number().to_bits(), "{name}");
  }
}

#[test]
fn leaves_let_go_fall_and_lie_the_same_through_changing_country_and_wind() {
  Fixture::tracked("falling-leaves").check_close("walks", WALKS, |args| played(args, false));
}

#[test]
fn a_gale_still_air_and_open_country_each_shed_the_same_leaves() {
  Fixture::tracked("falling-leaves")
    .check_close("steady", STEADY_WALKS, |args| played(args, false));
}

#[test]
fn a_leaf_that_is_away_and_a_broken_clock_leave_the_same_behind() {
  Fixture::tracked("falling-leaves").check_close("everyLeaf", 1, |args| played(args, true));
}
