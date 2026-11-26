//! `rules::mill_site` against `renderer/mill-site.js`, over the made-up world.

use super::support::{MadeUpWorld, landmark, spot};
use fixture_support::Fixture;
use rules::mill_site::mill_site;

/// Cases in the `millSite` group of `mill-site.json`, as `npm run fixtures` reports them.
const MILL_SITE_CASES: usize = 1454;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("mill-site").group_names(), ["millSite"]);
}

#[test]
fn mill_site_stands_the_mill_on_the_same_dry_open_ground() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  // Compared within the one tolerance: the cosine of a village's own x differs from
  // V8's in the last place for eight answers of this fixture.
  Fixture::tracked("mill-site").check_close("millSite", MILL_SITE_CASES, |args| {
    let manifest = world.manifest_at_sea_level(&args[0]);

    spot(mill_site(
      &manifest,
      &sampler,
      &landmark(&args[1], &args[2], &args[3]),
    ))
  });
}
