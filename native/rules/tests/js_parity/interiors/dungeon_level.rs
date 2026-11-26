//! `rules::interiors::dungeon::LevelPlan` against
//! `renderer/interiors/dungeon/level-plan.js`: the walls, floor, ways, furnishings,
//! pools and lights of a level, and where the avatar may stand in it.
//!
//! Compared within the one tolerance: a torch is placed on its wall by a sine and a
//! cosine. Everything that is not a number is compared exactly, and so is whether each
//! furnishing was made by the same builder with the same arguments.

use super::plan_support::{built_from, door_value, item_value};
use super::support::{point, spot};
use fixture_support::{Fixture, JsValue};
use rules::interiors::DungeonStyle;
use rules::interiors::dungeon::{
  CELL, DEPTH, LevelPlan, WALL_HEIGHT, cell_to_meters, meters_to_cell,
};

/// Cases in the `cells` group of `dungeon-level.json`.
const CELL_CASES: usize = 10;
/// Levels in the `levels` group.
const LEVELS: usize = 30;

/// A list of pairs as `[[x, z], ...]`.
fn pairs(places: &[(f64, f64)]) -> JsValue {
  places
    .iter()
    .map(|(x, z)| [*x, *z].into_iter().map(JsValue::from).collect::<JsValue>())
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("dungeon-level").group_names(),
    ["cells", "levels"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("dungeon-level").extra("constants");

  assert_eq!(constants.field("CELL").number().to_bits(), CELL.to_bits());
  assert_eq!(
    constants.field("WALL_HEIGHT").number().to_bits(),
    WALL_HEIGHT.to_bits()
  );
  assert_eq!(constants.field("DEPTH").count(), DEPTH);
}

#[test]
fn cells_and_meters_turn_into_each_other_the_same() {
  Fixture::tracked("dungeon-level").check("cells", CELL_CASES, |args| {
    let cell = args[0].number();

    [
      cell_to_meters(cell),
      meters_to_cell(cell_to_meters(cell)),
      meters_to_cell(cell * 1.7 - 20.0),
    ]
    .into_iter()
    .map(JsValue::from)
    .collect()
  });
}

#[test]
fn a_level_is_planned_the_same() {
  let fixture = Fixture::tracked("dungeon-level");
  let samples = fixture.extra("samples").count();
  let across = fixture.extra("across").number();
  let places: Vec<(f64, f64)> = (0..samples)
    .flat_map(|j| (0..samples).map(move |i| (i, j)))
    .map(|(i, j)| {
      let along = |index: u32| (f64::from(index) / f64::from(samples - 1) - 0.5) * across;

      (along(i), along(j))
    })
    .collect();

  fixture.check_close("levels", LEVELS, |args| {
    let style = DungeonStyle::named(args[0].text()).unwrap();
    let plan = LevelPlan::new(style, args[1].count(), args[2].count());
    let calls = args[3].list();

    assert_eq!(
      plan.items.len(),
      calls.len(),
      "furnishings of {:?}",
      &args[..3]
    );

    for (item, call) in plan.items.iter().zip(calls) {
      assert_eq!(*item, built_from(call), "{call:?} in {:?}", &args[..3]);
    }

    let marks = |ask: &dyn Fn(f64, f64) -> char| -> JsValue {
      let marks: String = places.iter().map(|(x, z)| ask(*x, *z)).collect();

      marks.as_str().into()
    };

    JsValue::object([
      ("title", plan.title.as_str().into()),
      (
        "look",
        JsValue::object([
          ("name", plan.look.name.into()),
          ("wall", plan.look.wall.into()),
          ("floor", plan.look.floor.into()),
          ("masonry", plan.look.masonry.into()),
        ]),
      ),
      ("walls", pairs(&plan.walls)),
      (
        "flags",
        plan
          .flags
          .iter()
          .map(|flag| {
            [flag.x, flag.z, flag.worn]
              .into_iter()
              .map(JsValue::from)
              .collect::<JsValue>()
          })
          .collect(),
      ),
      ("wayIn", spot(plan.way_in)),
      ("wayDown", spot(plan.way_down)),
      ("doors", plan.doors.iter().map(door_value).collect()),
      (
        "steps",
        plan
          .steps
          .iter()
          .map(|step| {
            JsValue::object([
              ("x", step.at.x.into()),
              ("y", step.at.y.into()),
              ("z", step.at.z.into()),
              ("h", step.h.into()),
            ])
          })
          .collect(),
      ),
      ("pit", plan.pit.into()),
      ("items", plan.items.iter().map(item_value).collect()),
      (
        "pools",
        plan
          .pools
          .iter()
          .map(|pool| {
            JsValue::object([
              ("x", pool.x.into()),
              ("z", pool.z.into()),
              ("wide", pool.wide.into()),
              ("long", pool.long.into()),
            ])
          })
          .collect(),
      ),
      (
        "lights",
        plan
          .lights
          .iter()
          .map(|light| {
            JsValue::object([
              ("x", light.x.into()),
              ("y", light.y.into()),
              ("z", light.z.into()),
              ("color", light.color.into()),
              ("power", light.power.into()),
            ])
          })
          .collect(),
      ),
      ("daylight", plan.daylight.map_or(JsValue::Null, point)),
      ("spawn", spot(plan.spawn)),
      ("dens", plan.dens.iter().copied().map(spot).collect()),
      ("verminSeed", plan.vermin_seed.into()),
      (
        "blocked",
        marks(&|x, z| if plan.blocked(x, z) { '#' } else { '.' }),
      ),
      (
        "clearance",
        marks(&|x, z| {
          if plan.clearance_at(x, z) > 1.0 {
            '^'
          } else {
            '_'
          }
        }),
      ),
    ])
  });
}
