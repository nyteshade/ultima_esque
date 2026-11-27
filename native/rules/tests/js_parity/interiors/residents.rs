//! `rules::interiors::ResidentDays` against `renderer/interiors/resident-days.js`.
//! Compared within the one tolerance: which way a person turns is sines, cosines and
//! arctangents. Who is away, asleep or in the way is compared exactly.

use super::support::{maybe_number, object, point};
use fixture_support::{Fixture, JsValue};
use rules::interiors::furnishing::furniture::{Habits, person};
use rules::interiors::furnishing::{Collider, Palette};
use rules::interiors::{Air, BED_TOP, ResidentDays, RoomPlan};

/// Scripted runs in the `runs` group of `interior-residents.json`.
const RUNS: usize = 3;

/// The posts the fixture's people keep.
const POSTS: [&str; 2] = ["innkeeper", "guard"];

/// An entry of an object the fixture holds, or `None` where it holds none by that name.
fn entry<'a>(value: &'a JsValue, name: &str) -> Option<&'a JsValue> {
  match value {
    JsValue::Object(entries) => entries.get(name),
    _ => None,
  }
}

/// A made-up place holding the fixture's people and nothing else.
fn place_of(people: &JsValue) -> RoomPlan {
  let items = people
    .list()
    .iter()
    .map(|who| {
      let (x, z) = (who.field("x").number(), who.field("z").number());
      let habits = Habits {
        bed: entry(who, "bed").map(|bed| (bed.field("x").number(), bed.field("z").number())),
        hours: entry(who, "hours")
          .map(|hours| (hours.list()[0].number(), hours.list()[1].number())),
        trade: entry(who, "trade")
          .map(|trade| *POSTS.iter().find(|post| **post == trade.text()).unwrap()),
      };
      let seat = maybe_number(entry(who, "seat"));
      let mut item = person(
        x,
        z,
        who.field("turn").number(),
        Palette::default(),
        seat,
        habits,
      );
      let girth = who.field("girth").number();

      item.collider = Some(Collider::new(x, z, girth, girth));

      item
    })
    .collect();

  RoomPlan {
    title: "taproom",
    outdoor: false,
    w: 14.0,
    d: 11.0,
    h: 4.2,
    wall: "#c8b996",
    floor: "#7d6a4c",
    planks: true,
    bare: false,
    cold: false,
    livestock: false,
    items,
  }
}

/// The fixture's people as `createResidentDays` takes them: each with the floor they
/// take up, and no plan round them.
fn people_of(people: &JsValue) -> Vec<(rules::interiors::furnishing::Person, f64)> {
  place_of(people)
    .items
    .iter()
    .filter_map(|item| Some((item.person?, item.collider?.hw)))
    .collect()
}

/// Plays a scripted run: everyone after each frame, and who is awake.
fn played(args: &[JsValue]) -> JsValue {
  played_by(args, true)
}

/// Plays a scripted run with the people made from their plans alone
/// (`ResidentDays::of_people`), as `createResidentDays` is given them.
fn played_from_plans(args: &[JsValue]) -> JsValue {
  played_by(args, false)
}

/// Plays a scripted run with the people put in a place (`ResidentDays::of`), or made from
/// their plans alone, and checks what each blocks against the place's colliders when they
/// are in one.
fn played_by(args: &[JsValue], in_a_place: bool) -> JsValue {
  let plan = place_of(&args[0]);
  let mut days = if in_a_place {
    ResidentDays::of(&plan)
  } else {
    ResidentDays::of_people(&people_of(&args[0]))
  };
  let beds: JsValue = days
    .residents()
    .iter()
    .map(|resident| resident.bed_at.map_or(JsValue::Null, point))
    .collect();
  let seated: JsValue = days
    .residents()
    .iter()
    .map(|resident| resident.seat.is_some().into())
    .collect();
  let frames: JsValue = args[1]
    .list()
    .iter()
    .map(|step| {
      let step = step.list();
      let air = Air {
        hour: step[1].number(),
        day: step[2].number(),
        fall: step[3].number(),
      };

      days.update(step[0].number(), &air, (step[4].number(), step[5].number()));

      // What each person blocks is what their collider is given.
      if in_a_place {
        let mut colliders = plan.colliders();

        days.clear_the_floor(&mut colliders);

        for (resident, collider) in days.residents().iter().zip(&colliders) {
          assert_eq!(resident.hw.to_bits(), collider.hw.to_bits());
        }
      }

      let residents: JsValue = days
        .residents()
        .iter()
        .map(|resident| {
          [
            resident.away.into(),
            resident.asleep.into(),
            resident.lying.into(),
            resident.facing.into(),
            resident.hw.into(),
          ]
          .into_iter()
          .collect::<JsValue>()
        })
        .collect();
      let awake: JsValue = days
        .awake()
        .into_iter()
        .map(|(x, z, trade)| {
          object(vec![
            ("x", Some(x.into())),
            ("z", Some(z.into())),
            (
              "trade",
              Some(trade.map_or(JsValue::Undefined, JsValue::from)),
            ),
          ])
        })
        .collect();

      JsValue::object([("residents", residents), ("awake", awake)])
    })
    .collect();

  JsValue::object([("beds", beds), ("seated", seated), ("frames", frames)])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("interior-residents").group_names(),
    ["runs"]
  );
}

#[test]
fn a_sleeper_lies_as_high_as_in_the_javascript() {
  let constants = Fixture::tracked("interior-residents").extra("constants");

  assert_eq!(
    constants.field("BED_TOP").number().to_bits(),
    BED_TOP.to_bits()
  );
}

#[test]
fn the_people_of_a_place_keep_the_same_day() {
  Fixture::tracked("interior-residents").check_close("runs", RUNS, played);
}

#[test]
fn people_made_from_their_plans_alone_keep_the_same_day() {
  Fixture::tracked("interior-residents").check_close("runs", RUNS, played_from_plans);
}
