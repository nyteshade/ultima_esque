//! `rules::wildlife` herds against `renderer/wildlife/herd-range.js`, over the made-up
//! world.
//!
//! A herd first stands where a sine and a cosine of a bearing scatter it, and an animal
//! picks where to graze by them, so settling, the steps and the journeys are compared
//! within the one tolerance of `Fixture::check_close`.
//!
//! A walking animal faces the arctangent of the way to where it is going, and stands at
//! the height of the ground under it: both come of its place, which over a whole journey
//! agrees with JavaScript's only within that tolerance, and both can then differ by
//! more. Each step is therefore held on its own (`steps`): from the animal exactly as
//! JavaScript had it before the frame and the numbers JavaScript drew in it, to
//! everything about the animal after. The journeys (`journeys`) then hold which squares
//! are kept and what carries from frame to frame.

use super::super::support::{MadeUpWorld, or_null, refusal};
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::wildlife::{Animal, GRAZERS, HERD_RANGE, HerdRange, settle_herd};
use world::Manifest;
use world::rng::Mulberry32;

/// Cases in the `settle` group of `herds.json`, as the generator reports them.
const SETTLE_CASES: usize = 665;
/// Cases in the `steps` group.
const STEP_CASES: usize = 1620;
/// Scripted journeys in the `journeys` group.
const JOURNEYS: usize = 3;

/// Everything about an animal, in the order `listed` in herds.cases.mjs gives it.
fn listed(animal: &Animal) -> JsValue {
  [
    animal.size.into(),
    animal.x.into(),
    animal.z.into(),
    animal.goal_x.into(),
    animal.goal_z.into(),
    animal.rest.into(),
    animal.stride.into(),
    animal.home_x.into(),
    animal.home_z.into(),
    animal.alarm.into(),
    animal.down.into(),
    animal.heading.into(),
    animal.neck.into(),
    animal.walking.into(),
    animal.y.into(),
  ]
  .into_iter()
  .collect::<JsValue>()
}

/// The animal a fixture lists, in the same order.
fn animal_of(listed: &JsValue) -> Animal {
  let listed = listed.list();

  Animal {
    size: listed[0].number(),
    x: listed[1].number(),
    z: listed[2].number(),
    goal_x: listed[3].number(),
    goal_z: listed[4].number(),
    rest: listed[5].number(),
    stride: listed[6].number(),
    home_x: listed[7].number(),
    home_z: listed[8].number(),
    alarm: listed[9].number(),
    down: listed[10].number(),
    heading: listed[11].number(),
    neck: listed[12].number(),
    walking: listed[13].boolean(),
    y: listed[14].number(),
  }
}

/// What carries from frame to frame, in the order `carried` in herds.cases.mjs gives it.
fn carried(animal: &Animal) -> JsValue {
  [
    animal.x.into(),
    animal.z.into(),
    animal.goal_x.into(),
    animal.goal_z.into(),
    animal.rest.into(),
    animal.stride.into(),
    animal.alarm.into(),
    animal.down.into(),
    animal.neck.into(),
    animal.walking.into(),
  ]
  .into_iter()
  .collect::<JsValue>()
}

/// The made-up world's manifest given another side, in tiles, as the fixture gives it.
fn manifest_of(world: &MadeUpWorld, side: &JsValue) -> Manifest {
  Manifest {
    width_tiles: side.count(),
    height_tiles: side.count(),
    ..world.manifest.clone()
  }
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("herds").group_names(),
    ["journeys", "settle", "steps"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("herds").extra("constants");
  let kinds = constants.field("GRAZERS").list();

  assert_eq!(
    constants.field("HERD_RANGE").number().to_bits(),
    HERD_RANGE.to_bits()
  );
  assert_eq!(kinds.len(), GRAZERS.len());

  for (theirs, (ground, kind)) in kinds.iter().zip(GRAZERS) {
    let theirs = theirs.list();

    assert_eq!(theirs[0].text(), ground);
    assert_eq!(theirs[1].text(), hex_text(kind.coat), "{ground}");
    assert_eq!(theirs[2].text(), hex_text(kind.belly), "{ground}");
    assert_eq!(
      theirs[3].number().to_bits(),
      kind.size.to_bits(),
      "{ground}"
    );
    assert_eq!(
      [
        theirs[4].boolean(),
        theirs[5].boolean(),
        theirs[6].boolean()
      ],
      [kind.horns, kind.antlers, kind.hump],
      "{ground}"
    );
  }
}

#[test]
fn the_same_herd_lives_in_each_square_of_the_map() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("herds").check_close("settle", SETTLE_CASES, |args| {
    let manifest = manifest_of(&world, &args[0]);

    match settle_herd(&manifest, &sampler, args[1].number(), args[2].number()) {
      Ok(herd) => or_null(herd.map(|herd| {
        JsValue::object([
          ("ground", herd.ground.into()),
          ("animals", herd.animals.iter().map(listed).collect()),
        ])
      })),
      Err(error) => refusal(error),
    }
  });
}

#[test]
fn an_animal_lives_through_each_frame_the_same() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("herds").check_close("steps", STEP_CASES, |args| {
    // The sea stands where the fixture has it: dry ground is measured from there.
    let manifest = Manifest {
      sea_level: args[6].number(),
      ..world.manifest.clone()
    };
    let mut animal = animal_of(&args[0]);
    let mut draws = args[5].list().iter().map(JsValue::number);
    let mut random = || draws.next().expect("no more draws than JavaScript made");

    animal.step(
      args[1].number(),
      [args[2].number(), args[3].number()],
      args[4].number(),
      &sampler,
      &manifest,
      &mut random,
    );

    assert_eq!(draws.next(), None, "fewer draws than JavaScript made");

    listed(&animal)
  });
}

#[test]
fn the_same_squares_are_kept_and_their_herds_fare_the_same_over_a_journey() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("herds").check_close("journeys", JOURNEYS, |args| {
    let mut generator = Mulberry32::new(args[0].count());
    let mut random = || generator.next_f64();
    let manifest = manifest_of(&world, &args[1]);
    let record_every = usize::try_from(args[3].count()).unwrap();
    let mut range = HerdRange::new(&manifest, &sampler);
    let mut recorded = Vec::new();

    for (at, frame) in args[2].list().iter().enumerate() {
      let frame = frame.list();

      range
        .step(
          frame[0].number(),
          [frame[1].number(), frame[2].number()],
          frame[3].number(),
          &mut random,
        )
        .expect("a square for every place of the journey");

      if at % record_every == 0 {
        recorded.push(
          range
            .squares()
            .map(|(sx, sy, herd)| {
              [
                sx.into(),
                sy.into(),
                or_null(herd.map(|herd| herd.animals.iter().map(carried).collect())),
              ]
              .into_iter()
              .collect::<JsValue>()
            })
            .collect::<JsValue>(),
        );
      }
    }

    recorded.into_iter().collect()
  });
}

#[test]
fn a_place_that_is_no_number_has_no_herds_and_is_refused() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let mut range = HerdRange::new(&world.manifest, &sampler);
  let mut random = || 0.5;

  for place in [
    [f64::NAN, 3.0],
    [3.0, f64::INFINITY],
    [f64::NEG_INFINITY, 0.0],
  ] {
    assert!(range.step(0.1, place, 1.0, &mut random).is_err());
    assert_eq!(range.squares().count(), 0);
  }

  // A place so far out that its square's number has no neighbours still has herds to
  // look for, and looking for them ends.
  range.step(0.1, [1e300, -1e300], 1.0, &mut random).unwrap();
  assert_eq!(range.squares().count(), 1);
}
