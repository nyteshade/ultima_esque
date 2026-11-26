//! `rules::chunk_fixture_sites` against `renderer/chunk-fixture-sites.js`, over the
//! made-up world with the settlements and bridges the fixture lists.
//!
//! A chimney's place is turned with the settlement by `Math.sin` and `Math.cos`, and some
//! answers of `chimneysOf` show the last place in which the platform's differ from V8's
//! (measured with Node 26.12 on macOS arm64), so it is compared within the one tolerance
//! of `Fixture::check_close`. Every answer of `landmarkSites` has JavaScript's bits and is
//! held to them; if another platform's sine differs in the last place there, the remedy
//! is the same. The bridges, the smoke and the sails have no transcendental in them.

use super::land_values::{chunk, cut, look, named, place, place_or_null, position};
use crate::support::{MadeUpWorld, landmark};
use fixture_support::Fixture;
use rules::chunk_fixture_sites::{
  MILL_SINK, MILLER_LOOK, MILLER_TURN, SAILS_START_SPREAD, bridge_sites, chimneys_of,
  landmark_sites, sails_turned, smoke_strength,
};
use rules::chunk_place::ChunkPlace;
use world::{Bridge, BridgeAxis, Landmark, Manifest};

/// Cases in the `landmarkSites` and `bridgeSites` groups of `chunk-fixture-sites.json`.
const CHUNK_CASES: usize = 61;
/// Cases in the `chimneysOf` group.
const CHIMNEYS_OF_CASES: usize = 168;
/// Cases in the `smokeStrength` group.
const SMOKE_STRENGTH_CASES: usize = 8;
/// Cases in the `sailsTurned` group.
const SAILS_TURNED_CASES: usize = 224;

/// Landmarks and bridges the fixture's manifest lists.
const LANDMARKS: usize = 12;
/// Bridges it lists.
const BRIDGES: usize = 6;

/// The made-up world's manifest with the fixture's landmarks and bridges.
fn settled(world: &MadeUpWorld, fixture: &Fixture) -> Manifest {
  let landmarks: Vec<Landmark> = fixture
    .extra("landmarks")
    .list()
    .iter()
    .map(|entry| Landmark {
      model: entry.field("model").text().to_owned(),
      name: entry.field("name").text().to_owned(),
      rotation: entry.field("rotation").number(),
      height: entry.field("height").number(),
      ..landmark(entry.field("kind"), entry.field("x"), entry.field("y"))
    })
    .collect();
  let bridges: Vec<Bridge> = fixture
    .extra("bridges")
    .list()
    .iter()
    .map(|entry| Bridge {
      x: entry.field("x").count(),
      y: entry.field("y").count(),
      axis: match entry.field("axis").text() {
        "ns" => BridgeAxis::NorthSouth,
        "ew" => BridgeAxis::EastWest,
        other => panic!("a bridge runs {other}"),
      },
      deck_height: entry.field("deckHeight").number(),
    })
    .collect();

  assert_eq!(landmarks.len(), LANDMARKS);
  assert_eq!(bridges.len(), BRIDGES);

  Manifest {
    landmarks,
    bridges,
    ..world.manifest.clone()
  }
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("chunk-fixture-sites").group_names(),
    [
      "bridgeSites",
      "chimneysOf",
      "figures",
      "landmarkSites",
      "sailsTurned",
      "smokeStrength"
    ]
  );
}

#[test]
fn landmark_sites_lists_the_same_landmarks_with_the_same_chimneys_mills_and_millers() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let fixture = Fixture::tracked("chunk-fixture-sites");
  let settled = settled(&world, &fixture);

  fixture.check("landmarkSites", CHUNK_CASES, |args| {
    let manifest = cut(&settled, &args[0], &args[1]);

    landmark_sites(&manifest, &sampler, chunk(&args[2]), chunk(&args[3]))
      .expect("country round every landmark of the fixture")
      .iter()
      .map(|site| {
        named(vec![
          ("landmark", position(site.index)),
          ("climate", site.climate.id().into()),
          ("place", place(site.place)),
          ("turn", site.turn.into()),
          (
            "chimneys",
            site.chimneys.iter().copied().map(place).collect(),
          ),
          ("mill", place_or_null(site.mill)),
          ("miller", place_or_null(site.miller)),
        ])
      })
      .collect()
  });
}

#[test]
fn bridge_sites_lays_the_same_bridges_the_same_way() {
  let world = MadeUpWorld::read();
  let fixture = Fixture::tracked("chunk-fixture-sites");
  let settled = settled(&world, &fixture);

  fixture.check("bridgeSites", CHUNK_CASES, |args| {
    let manifest = cut(&settled, &args[0], &args[1]);

    bridge_sites(&manifest, chunk(&args[2]), chunk(&args[3]))
      .iter()
      .map(|bridge| {
        named(vec![
          ("x", bridge.place.x.into()),
          ("y", bridge.place.y.into()),
          ("z", bridge.place.z.into()),
          ("turn", bridge.turn.into()),
        ])
      })
      .collect()
  });
}

#[test]
fn chimneys_of_puts_the_smoke_over_the_same_roofs() {
  Fixture::tracked("chunk-fixture-sites").check_close("chimneysOf", CHIMNEYS_OF_CASES, |args| {
    let stands = ChunkPlace {
      x: args[2].number(),
      y: args[3].number(),
      z: args[4].number(),
    };

    chimneys_of(args[0].text(), args[1].number(), stands)
      .into_iter()
      .map(place)
      .collect()
  });
}

#[test]
fn smoke_strength_banks_the_fire_as_far() {
  Fixture::tracked("chunk-fixture-sites").check("smokeStrength", SMOKE_STRENGTH_CASES, |args| {
    smoke_strength(args[0].number()).into()
  });
}

#[test]
fn sails_turned_turns_the_sails_as_far_in_the_same_wind() {
  Fixture::tracked("chunk-fixture-sites").check("sailsTurned", SAILS_TURNED_CASES, |args| {
    sails_turned(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn the_figures_are_the_ones_javascript_names() {
  Fixture::tracked("chunk-fixture-sites").check("figures", 1, |_| {
    named(vec![
      ("millSink", MILL_SINK.into()),
      ("millerLook", look(&MILLER_LOOK)),
      ("millerTurn", MILLER_TURN.into()),
      ("sailsStartSpread", SAILS_START_SPREAD.into()),
    ])
  });
}
