//! `world::WorldSampler` against `shared/world-sampler.mjs`, over the small made-up
//! world the fixture carries. The real map is covered by `sampler_whole_map.rs`.

use fixture_support::{Fixture, Grids, JsValue};
use world::{GridAxis, WorldError, WorldSampler};

/// Cases in each group of `world-sampler.json`, as `npm run fixtures` reports them.
const POSITION_CASES: usize = 560;
/// Cases in each `oblong…` group: every position with each of the four ways the map's
/// two axes can wrap or stop.
const OBLONG_CASES: usize = 1536;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("world-sampler").group_names(),
    [
      "blockedAt",
      "heightAt",
      "oblongBlockedAt",
      "oblongHeightAt",
      "oblongSpeedClassAt",
      "oblongTerrainAt",
      "speedClassAt",
      "terrainAt"
    ]
  );
}

#[test]
fn height_at_blends_heights_on_and_off_the_map() {
  let fixture = Fixture::tracked("world-sampler");
  let grids = Grids::from_fixture(&fixture);
  let sampler = grids.sampler();

  fixture.check("heightAt", POSITION_CASES, |args| {
    sampler.height_at(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn blocked_at_blends_blocked_values_on_and_off_the_map() {
  let fixture = Fixture::tracked("world-sampler");
  let grids = Grids::from_fixture(&fixture);
  let sampler = grids.sampler();

  fixture.check("blockedAt", POSITION_CASES, |args| {
    sampler
      .blocked_at(args[0].number(), args[1].number())
      .into()
  });
}

#[test]
fn speed_class_at_reads_the_nearest_vertex_with_ties_going_up() {
  let fixture = Fixture::tracked("world-sampler");
  let grids = Grids::from_fixture(&fixture);
  let sampler = grids.sampler();

  fixture.check("speedClassAt", POSITION_CASES, |args| {
    sampler
      .speed_class_at(args[0].number(), args[1].number())
      .into()
  });
}

#[test]
fn terrain_at_reads_the_strongest_terrain_of_the_nearest_vertex() {
  let fixture = Fixture::tracked("world-sampler");
  let grids = Grids::from_fixture(&fixture);
  let sampler = grids.sampler();

  fixture.check("terrainAt", POSITION_CASES, |args| {
    sampler
      .terrain_at(args[0].number(), args[1].number())
      .into()
  });
}

/// Runs one lookup over a group asked of the oblong world, whose cases start with
/// whether x wraps and whether y wraps.
fn check_oblong(group: &str, lookup: impl Fn(&WorldSampler<'_>, f64, f64) -> JsValue) {
  let fixture = Fixture::tracked("world-sampler");
  let grids = Grids::from_entry(&fixture.extra("oblong"));

  assert_ne!(grids.vertex_width, grids.vertex_height);

  fixture.check(group, OBLONG_CASES, |args| {
    let sampler = grids.sampler_wrapping(args[0].boolean(), args[1].boolean());

    lookup(&sampler, args[2].number(), args[3].number())
  });
}

#[test]
fn height_at_reads_an_oblong_world_wrapping_or_stopping_on_each_axis() {
  check_oblong("oblongHeightAt", |sampler, tx, ty| {
    sampler.height_at(tx, ty).into()
  });
}

#[test]
fn blocked_at_reads_an_oblong_world_wrapping_or_stopping_on_each_axis() {
  check_oblong("oblongBlockedAt", |sampler, tx, ty| {
    sampler.blocked_at(tx, ty).into()
  });
}

#[test]
fn speed_class_at_reads_an_oblong_world_wrapping_or_stopping_on_each_axis() {
  check_oblong("oblongSpeedClassAt", |sampler, tx, ty| {
    sampler.speed_class_at(tx, ty).into()
  });
}

#[test]
fn terrain_at_reads_an_oblong_world_wrapping_or_stopping_on_each_axis() {
  check_oblong("oblongTerrainAt", |sampler, tx, ty| {
    sampler.terrain_at(tx, ty).into()
  });
}

#[test]
fn a_sampler_refuses_grids_that_do_not_hold_width_times_height_vertices() {
  let fixture = Fixture::tracked("world-sampler");
  let grids = Grids::from_fixture(&fixture);
  let error = WorldSampler::from_grids(
    GridAxis {
      size: grids.vertex_width + 1,
      wraps: true,
    },
    GridAxis {
      size: grids.vertex_height,
      wraps: true,
    },
    grids.vertices_per_tile,
    &grids.heights,
    &grids.blocked,
    &grids.speed,
    &grids.material_ids,
  )
  .unwrap_err();

  assert!(matches!(error, WorldError::WrongShape { .. }));
  assert_eq!(
    error.to_string(),
    "heights: found 144, the manifest's sizes need 156"
  );
}
