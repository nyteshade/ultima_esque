//! `rules::harbour_site` against `renderer/harbour-site.js`, over the made-up world.

use super::support::{MadeUpWorld, landmark, landmark_covering, or_null, spot};
use fixture_support::{Fixture, JsValue};
use rules::harbour_site::{PIER_LENGTH, harbour_shore, lighthouse_site, ring_reaches};
use world::Manifest;

/// Cases in the `harbourShore` group of `harbour-site.json`, as `npm run fixtures`
/// reports them.
const HARBOUR_SHORE_CASES: usize = 2494;
/// Rings in the search for a shore: every 0.4 tiles from 1.2 to 6, both ends included.
const RINGS: usize = 13;
/// The nearest and the farthest ring, in tiles. Same values as in harbour-site.js.
const NEAREST_REACH: f64 = 1.2;
/// See [`NEAREST_REACH`].
const FARTHEST_REACH: f64 = 6.0;
/// How far the last ring may be from six tiles: the rounding of twelve steps of 0.4.
const ROUNDING: f64 = 1e-12;
/// Cases in the `harbourShoreOfFootprint` group.
const HARBOUR_SHORE_OF_FOOTPRINT_CASES: usize = 3600;
/// Cases in the `lighthouseSite` group.
const LIGHTHOUSE_SITE_CASES: usize = 2090;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("harbour-site").group_names(),
    ["harbourShore", "harbourShoreOfFootprint", "lighthouseSite"]
  );
}

#[test]
fn the_pier_is_as_long_as_the_javascript_one() {
  let constants = Fixture::tracked("harbour-site").extra("constants");

  assert_eq!(
    PIER_LENGTH.to_bits(),
    constants.field("PIER_LENGTH").number().to_bits()
  );
}

#[test]
fn harbour_shore_finds_the_same_shore_on_the_same_compass_point() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  // Compared within the one tolerance: sine differs from V8's in the last place for one
  // of the sixteen compass points, and one answer of this fixture shows it.
  Fixture::tracked("harbour-site").check_close("harbourShore", HARBOUR_SHORE_CASES, |args| {
    let manifest = Manifest {
      tile_size_meters: args[0].number(),
      ..world.manifest.clone()
    };
    let shore = harbour_shore(&manifest, &sampler, &landmark(&args[1], &args[2], &args[3]));

    or_null(shore.map(|shore| {
      JsValue::object([
        ("x", shore.x.into()),
        ("y", shore.y.into()),
        ("turn", shore.turn.into()),
      ])
    }))
  });
}

#[test]
fn harbour_shore_looks_from_the_edge_of_a_footprint_as_the_javascript_does() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  // Within the one tolerance, as above: the same sines and cosines are taken.
  Fixture::tracked("harbour-site").check_close(
    "harbourShoreOfFootprint",
    HARBOUR_SHORE_OF_FOOTPRINT_CASES,
    |args| {
      let shore = harbour_shore(&world.manifest, &sampler, &landmark_covering("town", args));

      or_null(shore.map(|shore| {
        JsValue::object([
          ("x", shore.x.into()),
          ("y", shore.y.into()),
          ("turn", shore.turn.into()),
        ])
      }))
    },
  );
}

#[test]
fn lighthouse_site_stands_the_tower_on_the_same_dry_ground() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  // Compared within the one tolerance: the rule calls sine and cosine, which differ from
  // V8's in the last place for some compass points, and two answers of this fixture show
  // it (measured with Node 26.12 on macOS arm64).
  Fixture::tracked("harbour-site").check_close("lighthouseSite", LIGHTHOUSE_SITE_CASES, |args| {
    let manifest = world.manifest_with(&args[0], &args[1]);

    spot(lighthouse_site(
      &manifest,
      &sampler,
      &landmark(&args[2], &args[3], &args[4]),
    ))
  });
}

#[test]
fn the_rings_reach_the_farthest_the_search_says_it_looks() {
  let reaches: Vec<f64> = ring_reaches().collect();

  assert_eq!(reaches.len(), RINGS);
  assert_eq!(reaches[0].to_bits(), NEAREST_REACH.to_bits());
  assert!(
    (reaches[RINGS - 1] - FARTHEST_REACH).abs() < ROUNDING,
    "the last ring is at {}",
    reaches[RINGS - 1]
  );
  assert!(reaches.windows(2).all(|pair| pair[0] < pair[1]));
}
