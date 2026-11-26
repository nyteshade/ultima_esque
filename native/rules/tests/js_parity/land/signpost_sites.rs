//! `rules::signpost_sites` against `renderer/signpost-sites.js`, over the made-up world
//! with roads laid on it, which the fixture carries. Bit for bit: the headings of the
//! arms are `Math.atan2` of whole steps, which every math library answers alike; if
//! another platform's differs in the last place, compare with `Fixture::check_close`.

use super::land_values::{chunk, cut, named, numbers, without_terrain};
use crate::support::MadeUpWorld;
use fixture_support::{Fixture, Grids, JsValue};
use rules::signpost_sites::{SignpostSite, signpost_sites};
use world::Manifest;

/// Cases in the `signpostSites` group of `signpost-sites.json`.
const SIGNPOST_SITES_CASES: usize = 86;
/// Cases in the `signpostsWithoutRoads` group.
const WITHOUT_ROADS_CASES: usize = 9;

/// Side of a chunk, in tiles, that the fixture cuts the world without roads into.
const CHUNK_TILES: u32 = 8;

/// One signpost as signpost-sites.js lists it.
fn site(site: &SignpostSite) -> JsValue {
  named(vec![
    ("x", site.x.into()),
    ("y", site.y.into()),
    ("z", site.z.into()),
    ("ways", numbers(&site.ways)),
  ])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("signpost-sites").group_names(),
    ["signpostSites", "signpostsWithoutRoads"]
  );
}

#[test]
fn signpost_sites_stands_the_same_posts_with_the_same_arms() {
  let world = MadeUpWorld::read();
  let fixture = Fixture::tracked("signpost-sites");
  let grids = Grids::from_fixture(&fixture);
  let sampler = grids.sampler();

  fixture.check("signpostSites", SIGNPOST_SITES_CASES, |args| {
    let manifest = cut(&world.manifest, &args[0], &args[1]);

    signpost_sites(&manifest, &sampler, chunk(&args[2]), chunk(&args[3]))
      .iter()
      .map(site)
      .collect()
  });
}

#[test]
fn signpost_sites_finds_none_where_the_catalog_has_no_road() {
  let world = MadeUpWorld::read();
  let fixture = Fixture::tracked("signpost-sites");
  let grids = Grids::from_fixture(&fixture);
  let sampler = grids.sampler();
  let manifest = Manifest {
    chunk_tiles: CHUNK_TILES,
    ..without_terrain(&world.manifest, "road")
  };

  fixture.check("signpostsWithoutRoads", WITHOUT_ROADS_CASES, |args| {
    signpost_sites(&manifest, &sampler, chunk(&args[0]), chunk(&args[1]))
      .iter()
      .map(site)
      .collect()
  });
}
