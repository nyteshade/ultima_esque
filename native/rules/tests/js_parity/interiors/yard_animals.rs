//! `rules::interiors::YardFlock` against `renderer/interiors/yard-flock.js`. Compared
//! within the one tolerance: an animal's steps, a sheep's legs and a hen's peck are
//! sines and cosines.

use super::support::boxed_yard;
use fixture_support::{Fixture, JsValue};
use rules::interiors::{ANIMALS, FEATHERS, HENS, YardFlock};
use world::rng::Mulberry32;

/// Scripted runs in the `runs` group of `yard-animals.json`.
const RUNS: usize = 2;

/// Plays a scripted run: which animals are hens, and every animal every few frames.
fn played(args: &[JsValue]) -> JsValue {
  let (half_w, half_d) = (args[0].number(), args[1].number());
  let blocked = boxed_yard(half_w, half_d, &args[2]);
  let mut draw = Mulberry32::new(args[3].count());
  let mut random = || draw.next_f64();
  let record_every = usize::try_from(args[5].count()).unwrap();
  let mut flock = YardFlock::new(half_w, half_d);
  let hens: JsValue = flock
    .animals()
    .iter()
    .map(|animal| animal.hen.into())
    .collect();
  let mut frames = Vec::new();

  for (frame, step) in args[4].list().iter().enumerate() {
    let step = step.list();

    flock.update(step[0].number(), step[1].number(), &blocked, &mut random);

    if frame % record_every == 0 {
      frames.push(
        flock
          .animals()
          .iter()
          .map(|animal| {
            let legs: JsValue = animal
              .legs
              .iter()
              .flatten()
              .copied()
              .map(JsValue::from)
              .collect();

            [
              animal.shown.into(),
              animal.walking.into(),
              animal.x.into(),
              animal.y.into(),
              animal.z.into(),
              animal.turn.into(),
              animal.rest.into(),
              animal.stride.into(),
              animal.down.into(),
              animal.nod.into(),
              animal.neck.into(),
              legs,
            ]
            .into_iter()
            .collect::<JsValue>()
          })
          .collect::<JsValue>(),
      );
    }
  }

  JsValue::object([("hens", hens), ("frames", frames.into_iter().collect())])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("yard-animals").group_names(), ["runs"]);
}

#[test]
fn a_village_keeps_as_many_animals_of_the_same_colours() {
  let fixture = Fixture::tracked("yard-animals");
  let constants = fixture.extra("constants");
  let feathers = fixture.extra("feathers");
  let colours: Vec<&str> = feathers.list().iter().map(JsValue::text).collect();

  assert_eq!(
    usize::try_from(constants.field("ANIMALS").count()).unwrap(),
    ANIMALS
  );
  assert_eq!(
    usize::try_from(constants.field("HENS").count()).unwrap(),
    HENS
  );
  assert_eq!(colours, FEATHERS);
}

#[test]
fn hens_and_sheep_do_the_same_through_a_day_and_a_night() {
  Fixture::tracked("yard-animals").check_close("runs", RUNS, played);
}
