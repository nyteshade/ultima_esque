//! `rules::interiors::TownsfolkWalks` against `renderer/interiors/townsfolk-walks.js`.
//! Compared within the one tolerance: which way a person faces is an arctangent. Who
//! they are, where they go and when they are out are compared exactly.

use super::support::{boxed_yard, object};
use fixture_support::{Fixture, JsValue};
use rules::interiors::TownsfolkWalks;

/// Scripted runs in the `runs` group of `interior-townsfolk.json`.
const RUNS: usize = 5;

/// Plays a scripted run: who the townsfolk are, and everyone every few frames.
fn played(args: &[JsValue]) -> JsValue {
  let (half_w, half_d) = (args[1].number(), args[2].number());
  let blocked = boxed_yard(half_w, half_d, &args[3]);
  let haunts = args[4]
    .list()
    .iter()
    .map(|haunt| (haunt.list()[0].number(), haunt.list()[1].number()))
    .collect();
  let record_every = usize::try_from(args[6].count()).unwrap();
  let mut folk = TownsfolkWalks::new(args[0].count(), half_w, half_d, haunts, &blocked);
  let text = |value: Option<&'static str>| value.map(JsValue::from);
  let looks: JsValue = folk
    .people()
    .iter()
    .map(|person| {
      object(vec![
        ("tunic", text(person.look.tunic)),
        ("hose", text(person.look.hose)),
        ("hair", text(person.look.hair)),
        ("skin", text(person.look.skin)),
        ("cloak", text(person.look.cloak)),
        ("skirt", person.look.skirt.map(JsValue::from)),
        (
          "hat",
          Some(text(person.look.hat).unwrap_or(JsValue::Undefined)),
        ),
        ("girth", person.look.girth.map(JsValue::from)),
        ("height", person.look.height.map(JsValue::from)),
        ("lantern", Some(person.lantern.into())),
      ])
    })
    .collect();
  let mut frames = Vec::new();

  for (frame, step) in args[5].list().iter().enumerate() {
    let step = step.list();

    folk.update(
      step[0].number(),
      step[1].number(),
      (step[2].number(), step[3].number()),
      &blocked,
    );

    if frame % record_every == 0 {
      let people: JsValue = folk
        .people()
        .iter()
        .map(|person| {
          [
            person.out.into(),
            person.lit.into(),
            person.at.0.into(),
            person.at.1.into(),
            person.goal.0.into(),
            person.goal.1.into(),
            person.wait.into(),
            person.stuck.into(),
            person.turn.into(),
            person.speed.into(),
          ]
          .into_iter()
          .collect::<JsValue>()
        })
        .collect();
      let abroad: JsValue = folk
        .abroad()
        .into_iter()
        .map(|(x, z)| [x, z].into_iter().map(JsValue::from).collect::<JsValue>())
        .collect();

      frames.push(JsValue::object([("people", people), ("abroad", abroad)]));
    }
  }

  JsValue::object([("looks", looks), ("frames", frames.into_iter().collect())])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("interior-townsfolk").group_names(),
    ["runs"]
  );
}

#[test]
fn the_townsfolk_are_the_same_people_and_walk_the_same_ways() {
  Fixture::tracked("interior-townsfolk").check_close("runs", RUNS, played);
}
