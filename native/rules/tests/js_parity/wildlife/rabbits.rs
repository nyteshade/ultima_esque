//! `rules::wildlife` rabbits against `renderer/wildlife/rabbit-warren.js`, over the
//! made-up world.
//!
//! A rabbit is found by a sine and a cosine of a bearing and runs by them, so its steps
//! and its walks are compared within the one tolerance of `Fixture::check_close`. Where
//! a rabbit can be and where hares are white are lookups and are held exactly.
//!
//! A bolting rabbit turns to the arctangent of how it stands from the avatar: the
//! difference of two places, which over a whole walk agree with JavaScript's only
//! within that tolerance, so the turn can differ by more. Each step is therefore held on
//! its own (`steps`): from the rabbit exactly as JavaScript had it before the frame and
//! the numbers JavaScript drew in it, to everything about the rabbit after. The walks
//! (`walks`) then hold what carries from frame to frame: where each rabbit is, whether it
//! shows, how high its hop has it and its coat.

use super::super::support::MadeUpWorld;
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::wildlife::{
  RABBIT_COATS, RABBIT_HOME, Rabbit, RabbitLand, RabbitWarren, WARREN, WHITE_COUNTRY, WINTER_COAT,
};
use world::Manifest;
use world::rng::Mulberry32;

/// Cases in the `newRabbit` group of `rabbits.json`, as the generator reports them.
const NEW_RABBIT_CASES: usize = 7;
/// Cases in the `homely` group.
const HOMELY_CASES: usize = 614;
/// Cases in the `white` group.
const WHITE_CASES: usize = 346;
/// Cases in the `steps` group.
const STEP_CASES: usize = 1087;
/// Scripted walks in the `walks` group.
const WALKS: usize = 3;

/// Everything about a rabbit, in the order `listed` in rabbits.cases.mjs gives it.
fn listed(rabbit: &Rabbit) -> JsValue {
  [
    rabbit.x.into(),
    rabbit.z.into(),
    rabbit.placed.into(),
    rabbit.turn.into(),
    rabbit.fear.into(),
    rabbit.hop.into(),
    rabbit.rest.into(),
    rabbit.white.into(),
    rabbit.visible.into(),
    rabbit.y.into(),
    rabbit.leap.into(),
    rabbit.tilt.into(),
    rabbit.ears.into(),
  ]
  .into_iter()
  .collect::<JsValue>()
}

/// The rabbit a fixture lists, in the same order.
fn rabbit_of(listed: &JsValue) -> Rabbit {
  let listed = listed.list();

  Rabbit {
    x: listed[0].number(),
    z: listed[1].number(),
    placed: listed[2].boolean(),
    turn: listed[3].number(),
    fear: listed[4].number(),
    hop: listed[5].number(),
    rest: listed[6].number(),
    white: listed[7].boolean(),
    visible: listed[8].boolean(),
    y: listed[9].number(),
    leap: listed[10].number(),
    tilt: listed[11].number(),
    ears: listed[12].number(),
  }
}

/// The made-up world's ground as rabbits know it, blocked where the world's own grid
/// says so, as the fixture has it.
fn land_of<'world>(
  manifest: &'world Manifest,
  sampler: &'world world::WorldSampler<'world>,
) -> RabbitLand<'world, impl Fn(f64, f64) -> bool> {
  RabbitLand {
    manifest,
    sampler,
    blocked: |x, y| sampler.blocked_at(x, y) >= 0.5,
  }
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("rabbits").group_names(),
    ["homely", "newRabbit", "steps", "walks", "white"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("rabbits").extra("constants");
  let texts = |name: &str| -> Vec<String> {
    constants
      .field(name)
      .list()
      .iter()
      .map(|text| text.text().to_owned())
      .collect()
  };

  assert_eq!(
    usize::try_from(constants.field("WARREN").count()).unwrap(),
    WARREN
  );
  assert_eq!(texts("RABBIT_HOME"), RABBIT_HOME);
  assert_eq!(texts("WHITE_COUNTRY"), WHITE_COUNTRY);
  assert_eq!(constants.field("WINTER_COAT").text(), hex_text(WINTER_COAT));
  assert_eq!(
    texts("RABBIT_COATS"),
    RABBIT_COATS.into_iter().map(hex_text).collect::<Vec<_>>()
  );
}

#[test]
fn a_rabbit_starts_the_same() {
  Fixture::tracked("rabbits").check("newRabbit", NEW_RABBIT_CASES, |args| {
    listed(&Rabbit::new(args[0].number()))
  });
}

#[test]
fn a_rabbit_can_be_in_the_same_places() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("rabbits").check("homely", HOMELY_CASES, |args| {
    let manifest = world.manifest_at_sea_level(&args[0]);

    land_of(&manifest, &sampler)
      .homely(args[1].number(), args[2].number())
      .into()
  });
}

#[test]
fn hares_are_white_in_the_same_places() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let land = land_of(&world.manifest, &sampler);

  Fixture::tracked("rabbits").check("white", WHITE_CASES, |args| {
    land.white(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_rabbit_lives_through_each_frame_the_same() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let land = land_of(&world.manifest, &sampler);

  Fixture::tracked("rabbits").check_close("steps", STEP_CASES, |args| {
    let mut rabbit = rabbit_of(&args[0]);
    let mut draws = args[5].list().iter().map(JsValue::number);
    let mut random = || draws.next().expect("no more draws than JavaScript made");

    rabbit.step(
      args[1].number(),
      [args[2].number(), args[3].number()],
      args[4].number(),
      &land,
      &mut random,
    );

    assert_eq!(draws.next(), None, "fewer draws than JavaScript made");

    listed(&rabbit)
  });
}

#[test]
fn the_warren_is_found_lost_and_frightened_the_same_over_a_walk() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let land = land_of(&world.manifest, &sampler);

  Fixture::tracked("rabbits").check_close("walks", WALKS, |args| {
    let mut generator = Mulberry32::new(args[0].count());
    let mut random = || generator.next_f64();
    let record_every = usize::try_from(args[2].count()).unwrap();
    let mut warren = RabbitWarren::new();
    let mut recorded = Vec::new();

    for (at, frame) in args[1].list().iter().enumerate() {
      let frame = frame.list();
      let rabbits = warren.step(
        frame[0].number(),
        [frame[1].number(), frame[2].number()],
        frame[3].number(),
        &land,
        &mut random,
      );

      if at % record_every == 0 {
        recorded.push(
          rabbits
            .iter()
            .map(|rabbit| {
              [
                rabbit.visible.into(),
                rabbit.placed.into(),
                rabbit.x.into(),
                rabbit.z.into(),
                rabbit.leap.into(),
                rabbit.white.into(),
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
