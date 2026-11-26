//! `rules::swimmer_rings` against `renderer/swimmer-rings.js`.

use super::support::{sampler_of, walk_world};
use fixture_support::{Fixture, JsValue};
use rules::avatar::{AvatarState, AvatarWorld};
use rules::water_surface::Sea;
use rules::{
  Collision, MOVING_FROM, SPLASH_SIZES, STROKE_SIZE, STROKES_MOVING, STROKES_TREADING, Swimmer,
  SwimmerRings, TREADING_SIZE, WADING_FROM, is_wading,
};

/// Cases in the `isWading` group of `swimmer-rings.json`, as `npm run fixtures` reports
/// them.
const IS_WADING_CASES: usize = 140;
/// Scripted swims in the `swims` group.
const SWIMS: usize = 4;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("swimmer-rings").group_names(),
    ["isWading", "swims"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("swimmer-rings").extra("constants");

  for (name, value) in [
    ("STROKE_SIZE", STROKE_SIZE),
    ("TREADING_SIZE", TREADING_SIZE),
    ("STROKES_MOVING", STROKES_MOVING),
    ("STROKES_TREADING", STROKES_TREADING),
    ("MOVING_FROM", MOVING_FROM),
    ("WADING_FROM", WADING_FROM),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }

  assert!(
    constants
      .field("SPLASH_SIZES")
      .same_as(&SPLASH_SIZES.into_iter().map(JsValue::from).collect())
  );
}

#[test]
fn wading_is_being_in_the_surface_and_on_nothing_above_it() {
  Fixture::tracked("swimmer-rings").check("isWading", IS_WADING_CASES, |args| {
    let avatar = Swimmer {
      speed: 0.0,
      flying: args[0].boolean(),
      swimming: false,
      submerged: args[1].boolean(),
    };

    is_wading(
      &avatar,
      args[2].number(),
      args[3].number(),
      args[4].number(),
    )
    .into()
  });
}

#[test]
fn a_swimmer_leaves_the_same_rings_frame_by_frame() {
  Fixture::tracked("swimmer-rings").check("swims", SWIMS, |args| {
    let mut rings = SwimmerRings::default();

    args[0]
      .list()
      .iter()
      .map(|step| {
        let step = step.list();
        let avatar = Swimmer {
          speed: step[1].number(),
          flying: step[2].boolean(),
          swimming: step[3].boolean(),
          submerged: step[4].boolean(),
        };

        rings
          .step(step[0].number(), &avatar, step[5].boolean())
          .into_iter()
          .map(JsValue::from)
          .collect::<JsValue>()
      })
      .collect()
  });
}

/// A speed for the avatar of the test below, in tiles a second: any that is not 0.
const SOME_SPEED: f64 = 0.37;

#[test]
fn a_swimmer_is_the_avatars_own_speed_and_its_three_flags_each_under_its_own_name() {
  let world = walk_world();
  let sampler = sampler_of(&world);
  let collision = Collision::new(&world, &sampler).unwrap();
  let avatar_world = AvatarWorld {
    manifest: &world.manifest,
    sampler: &sampler,
    collision: &collision,
    // The sea at its first moment, with the tide at mean level.
    sea: Sea::of(&world.manifest, 0.0, 0.0),
  };
  let standing = AvatarState::standing_at(&avatar_world, 3.5, 3.5);

  // One flag up at a time, so that a flag read from another's place shows.
  for raised in 0..3 {
    let mut avatar = standing;

    avatar.speed = SOME_SPEED;
    avatar.flying = raised == 0;
    avatar.swimming = raised == 1;
    avatar.submerged = raised == 2;

    assert_eq!(
      Swimmer::from(&avatar),
      Swimmer {
        speed: SOME_SPEED,
        flying: raised == 0,
        swimming: raised == 1,
        submerged: raised == 2,
      }
    );
  }
}
