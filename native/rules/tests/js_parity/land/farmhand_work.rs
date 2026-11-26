//! `rules::farmhand_work` against `renderer/farmhand-work.js`.
//!
//! The stroke of the hoe is `Math.sin`. Every answer in this fixture has JavaScript's
//! bits all the same (measured with Node 26.12 on macOS arm64) and is held to them; if
//! another platform's sine differs in the last place, compare `hoeStroke` with
//! `Fixture::check_close`.

use super::land_values::{hex, look, named};
use fixture_support::{Fixture, JsValue};
use rules::farmhand_work::{
  BEAT_APART, FARMHAND_HOSE, HOE, SMOCKS, farmhand_heading, farmhand_look, hoe_stroke,
};

/// Cases in the `farmhandLook` and `farmhandHeading` groups of `farmhand-work.json`.
const KEY_CASES: usize = 323;
/// Cases in the `hoeStroke` group.
const HOE_STROKE_CASES: usize = 42;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("farmhand-work").group_names(),
    ["farmhandHeading", "farmhandLook", "figures", "hoeStroke"]
  );
}

#[test]
fn farmhand_look_dresses_every_farmhand_the_same() {
  Fixture::tracked("farmhand-work").check("farmhandLook", KEY_CASES, |args| {
    let worn = farmhand_look(args[0].count());
    let JsValue::Object(mut entries) = look(&worn) else {
      panic!("a look is an object");
    };

    entries.insert("skirt".to_owned(), worn.skirt.into());

    JsValue::Object(entries)
  });
}

#[test]
fn farmhand_heading_faces_every_farmhand_the_same_way() {
  Fixture::tracked("farmhand-work").check("farmhandHeading", KEY_CASES, |args| {
    farmhand_heading(args[0].count()).into()
  });
}

#[test]
fn hoe_stroke_bends_a_farmhand_as_far_at_the_same_moment() {
  Fixture::tracked("farmhand-work").check("hoeStroke", HOE_STROKE_CASES, |args| {
    let bend = hoe_stroke(args[0].number(), args[1].count());

    named(vec![
      ("stroke", bend.stroke.into()),
      ("lean", bend.lean.into()),
    ])
  });
}

#[test]
fn the_figures_are_the_ones_javascript_names() {
  Fixture::tracked("farmhand-work").check("figures", 1, |_| {
    let [x, y, z] = HOE.held_at;

    named(vec![
      ("smocks", SMOCKS.into_iter().map(hex).collect()),
      ("hose", hex(FARMHAND_HOSE)),
      (
        "hoe",
        named(vec![
          ("x", x.into()),
          ("y", y.into()),
          ("z", z.into()),
          ("tilt", HOE.tilt.into()),
          ("length", HOE.length.into()),
          ("radius", HOE.radius.into()),
        ]),
      ),
      ("beatApart", BEAT_APART.into()),
    ])
  });
}
