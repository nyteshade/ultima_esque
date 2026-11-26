//! `rules::interiors::PlanLayout` against `renderer/interiors/plan-layout.js`: the
//! doors, haunts, lamps and chimneys of every planned place, where grass grows, and how
//! the camera behaves. Bit for bit.

use super::plan_support::{door_value, plan_of};
use super::support::{point, read_point, spot};
use fixture_support::{Fixture, JsValue};
use rules::interiors::rooms::plan_for;
use rules::interiors::{PlaceKind, PlanLayout, RoomPlan};

/// Places in the `planLayout` group of `build-plan.json`.
const PLACES: usize = 94;
/// Cases in the `confine` group.
const CONFINE_CASES: usize = 405;

/// The grid of places `over` in `build-plan.cases.mjs` asks about, row by row.
fn over(plan: &RoomPlan, samples: u32) -> Vec<(f64, f64)> {
  let along = |index: u32, size: f64| (f64::from(index) / f64::from(samples - 1) - 0.5) * size;

  (0..samples)
    .flat_map(|j| (0..samples).map(move |i| (i, j)))
    .map(|(i, j)| (along(i, plan.w), along(j, plan.d)))
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("build-plan").group_names(),
    ["confine", "planLayout"]
  );
}

#[test]
fn a_plan_comes_to_the_same_doors_haunts_lamps_and_camera() {
  let fixture = Fixture::tracked("build-plan");
  let samples = fixture.extra("samples").count();

  fixture.check("planLayout", PLACES, |args| {
    let plan = plan_of(args);
    let layout = PlanLayout::of(&plan);
    let places = over(&plan, samples);
    let covered: String = places
      .iter()
      .map(|(x, z)| if layout.covered(*x, *z) { '#' } else { '.' })
      .collect();

    JsValue::object([
      ("doors", layout.doors.iter().map(door_value).collect()),
      ("haunts", layout.haunts.iter().copied().map(spot).collect()),
      ("folk", layout.folk.into()),
      ("lamps", layout.lamps.iter().copied().map(point).collect()),
      (
        "chimneys",
        layout.chimneys.iter().copied().map(point).collect(),
      ),
      ("sleepers", layout.sleepers.into()),
      ("maxDistance", layout.max_distance.into()),
      ("pitch", layout.pitch.into()),
      ("covered", covered.as_str().into()),
      (
        "clearance",
        places
          .iter()
          .map(|(x, z)| layout.clearance_at(*x, *z).into())
          .collect(),
      ),
    ])
  });
}

#[test]
fn a_camera_is_drawn_in_to_the_same_place() {
  Fixture::tracked("build-plan").check("confine", CONFINE_CASES, |args| {
    let kind = PlaceKind::named(args[0].text()).unwrap();
    let layout = PlanLayout::of(&plan_for(kind, args[1].count(), None));
    let (position, focus) = (read_point(&args[2]), read_point(&args[3]));
    let kept = layout.confine(
      [position.x, position.y, position.z],
      [focus.x, focus.y, focus.z],
    );

    JsValue::object([
      ("x", kept[0].into()),
      ("y", kept[1].into()),
      ("z", kept[2].into()),
    ])
  });
}
