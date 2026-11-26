//! `rules::harbour_fittings` against `renderer/harbour-fittings.js`, over the made-up
//! world.
//!
//! Where the pier meets the shore comes of `Math.sin` and `Math.cos`, and some answers
//! show the last place in which the platform's differ from V8's (measured with Node 26.12
//! on macOS arm64), so `harbourSite` is compared within the one tolerance of
//! `Fixture::check_close`. A gull's hop is `Math.sin` and `Math.pow`, yet every answer in
//! this fixture has JavaScript's bits and is held to them; if another platform's differ
//! in the last place, the remedy is the same. The gulls' facings and the beams have no
//! transcendental in them.

use super::land_values::{chunk, look, named, numbers, place, place_or_null};
use crate::support::{MadeUpWorld, landmark};
use fixture_support::{Fixture, JsValue};
use rules::chunk_place::ChunkPlace;
use rules::harbour_fittings::{
  ANGLER_AT, ANGLER_LOOK, GULL_PERCH, GULL_POSTS, KEEPER_LOOK, KEEPER_TURN, PIER_LANTERN_AT,
  PIER_LANTERN_SIZE, ROD, beam_sweep, gull_shift, gull_turn, harbour,
};
use world::Manifest;

/// Cases in the `harbourSite` group of `harbour-fittings.json`.
const HARBOUR_SITE_CASES: usize = 1346;
/// Cases in the `gullTurn` group.
const GULL_TURN_CASES: usize = 3;
/// Cases in the `gullShift` group.
const GULL_SHIFT_CASES: usize = 26;
/// Cases in the `beamSweep` group.
const BEAM_SWEEP_CASES: usize = 48;

/// Three figures as `{ x, y, z }`.
fn xyz([x, y, z]: [f64; 3]) -> JsValue {
  place(ChunkPlace { x, y, z })
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("harbour-fittings").group_names(),
    [
      "beamSweep",
      "figures",
      "gullShift",
      "gullTurn",
      "harbourSite"
    ]
  );
}

#[test]
fn harbour_lays_the_same_pier_and_stands_the_same_light_and_keeper() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let fixture = Fixture::tracked("harbour-fittings");
  let chunk_tiles = fixture.extra("chunkTiles").count();

  fixture.check_close("harbourSite", HARBOUR_SITE_CASES, |args| {
    let manifest = Manifest {
      chunk_tiles,
      ..world.manifest_with(&args[0], &args[1])
    };
    let port = landmark(&args[2], &args[3], &args[4]);

    harbour(&manifest, &sampler, &port, chunk(&args[5]), chunk(&args[6])).map_or(
      JsValue::Null,
      |found| {
        named(vec![
          ("x", found.place.x.into()),
          ("y", found.place.y.into()),
          ("z", found.place.z.into()),
          ("turn", found.turn.into()),
          ("lighthouse", place_or_null(found.lighthouse)),
          ("keeper", place_or_null(found.keeper)),
        ])
      },
    )
  });
}

#[test]
fn gull_turn_faces_each_gull_the_same_way() {
  Fixture::tracked("harbour-fittings").check("gullTurn", GULL_TURN_CASES, |args| {
    gull_turn(args[0].count()).into()
  });
}

#[test]
fn gull_shift_shifts_each_gull_as_far_at_the_same_moment() {
  Fixture::tracked("harbour-fittings").check("gullShift", GULL_SHIFT_CASES, |args| {
    let shift = gull_shift(args[0].number(), args[1].count());

    named(vec![("tip", shift.tip.into()), ("y", shift.y.into())])
  });
}

#[test]
fn beam_sweep_shows_the_beams_as_bright_and_as_far_round() {
  Fixture::tracked("harbour-fittings").check("beamSweep", BEAM_SWEEP_CASES, |args| {
    let beam = beam_sweep(args[0].number(), args[1].number());

    named(vec![
      ("opacity", beam.opacity.into()),
      ("shown", beam.shown.into()),
      ("turn", beam.turn.into()),
    ])
  });
}

#[test]
fn the_figures_are_the_ones_javascript_names() {
  Fixture::tracked("harbour-fittings").check("figures", 1, |_| {
    let [rod_x, rod_y, rod_z] = ROD.held_at;

    named(vec![
      ("anglerAt", xyz(ANGLER_AT)),
      ("anglerLook", look(&ANGLER_LOOK)),
      (
        "rod",
        named(vec![
          ("x", rod_x.into()),
          ("y", rod_y.into()),
          ("z", rod_z.into()),
          ("tilt", ROD.tilt.into()),
          ("length", ROD.length.into()),
          ("tip", ROD.tip.into()),
          ("butt", ROD.butt.into()),
        ]),
      ),
      ("lanternAt", xyz(PIER_LANTERN_AT)),
      ("lanternSize", xyz(PIER_LANTERN_SIZE)),
      (
        "gullPosts",
        GULL_POSTS.iter().map(|post| numbers(post)).collect(),
      ),
      ("gullPerch", GULL_PERCH.into()),
      ("keeperLook", look(&KEEPER_LOOK)),
      ("keeperTurn", KEEPER_TURN.into()),
    ])
  });
}
