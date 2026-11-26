//! `rules::interiors::yard_sizes` against `renderer/interiors/yard-sizes.js`. Bit for
//! bit.

use super::support::{numbers, range_refusal};
use fixture_support::{Fixture, JsValue};
use rules::interiors::yard_sizes::{DEFENDED, GATE_WIDTH, YARD_WALL_THICK, merlons, yard_walls};

/// Cases in the `yardWalls` group of `yard-shell.json`.
const YARD_WALLS_CASES: usize = 24;
/// Cases in the `merlons` group.
const MERLONS_CASES: usize = 263;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("yard-shell").group_names(),
    ["merlons", "yardWalls"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("yard-shell").extra("constants");

  for (name, value) in [
    ("DEFENDED", DEFENDED),
    ("GATE_WIDTH", GATE_WIDTH),
    ("YARD_WALL_THICK", YARD_WALL_THICK),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn a_yard_is_walled_by_the_same_stretches() {
  Fixture::tracked("yard-shell").check("yardWalls", YARD_WALLS_CASES, |args| {
    yard_walls(args[0].number(), args[1].number())
      .into_iter()
      .map(|wall| {
        JsValue::object([
          ("w", wall.w.into()),
          ("d", wall.d.into()),
          ("x", wall.x.into()),
          ("z", wall.z.into()),
        ])
      })
      .collect()
  });
}

#[test]
fn a_defended_wall_has_the_same_teeth() {
  Fixture::tracked("yard-shell").check("merlons", MERLONS_CASES, |args| {
    let teeth = merlons(args[0].number(), args[1].number(), args[2].number());

    range_refusal(teeth, |teeth| {
      JsValue::object([
        ("along", teeth.along.into()),
        ("span", teeth.span.into()),
        ("offsets", numbers(&teeth.offsets)),
      ])
    })
  });
}
