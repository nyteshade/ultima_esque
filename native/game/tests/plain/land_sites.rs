//! Every landmark at true scale: what stands for each, how it meets its ground, where the
//! ground is built on, and the parts that turn.

use game::{Land, MOST_FALL, SITE_REACH, Standing, Subject};
use models::{BuildingKind, Monument, Motion, Vec3};
use render::PlacedThing;
use rules::harbour_site::{harbour_shore, lighthouse_site};
use world::wrap::nearest_wrapped_delta;

use crate::meridian::meridian;
use crate::places::first_of_model;

/// How far apart the places tried for open country are, in tiles: half a chunk, so a map
/// of any size is swept in a few hundred steps.
const SWEEP_TILES: usize = 16;

/// The landmark models that stand for one monument, each matched in the test of
/// monuments below.
const MONUMENT_MODELS: [&str; 5] = ["shrine", "cave", "ruins", "menhir", "waystone"];

/// Whether a standing thing is a building of one kind.
fn is_building(stood: &Standing, kind: BuildingKind) -> bool {
  matches!(&stood.subject, Subject::Building { plan, .. } if plan.kind == kind)
}

#[test]
fn every_landmark_of_the_world_is_laid_out_within_reach_of_its_own_place() {
  let world = meridian();
  let land = Land::new(world.clone(), 1.0);
  let tile = world.manifest.tile_size_meters;
  let mut stood_in_all = 0;

  for (index, landmark) in world.manifest.landmarks.iter().enumerate() {
    let site = land.site(index).unwrap();

    assert!(!site.standings.is_empty(), "{} has nothing", landmark.name);

    for stood in &site.standings {
      let away = (stood.x - landmark.x * tile).hypot(stood.z - landmark.y * tile);

      assert!(
        away <= SITE_REACH,
        "{}: a thing {away} m off",
        landmark.name
      );
    }

    // No building stands on ground that falls further than the rule allows.
    assert!(
      site.report.worst_fall_stood <= MOST_FALL,
      "{}",
      landmark.name
    );
    assert!(site.report.stood <= site.report.wished);
    stood_in_all += site.standings.len();
  }

  let landmarks = world.manifest.landmarks.len();

  // Every landmark the manifest lists was swept, and the first past the end is refused.
  assert!(landmarks > 0);
  assert!(land.site(landmarks).is_err());
  // Thousands of things: a sweep that laid nothing out proves nothing.
  assert!(stood_in_all > 5_000, "{stood_in_all} things stand");
}

#[test]
fn a_landmark_is_laid_out_the_same_every_time() {
  let world = meridian();
  let (one, other) = (Land::new(world.clone(), 1.0), Land::new(world, 1.0));

  // The first keep, the first town and the first village the manifest lists.
  for model in ["keep", "town", "village"] {
    let (index, _) = first_of_model(model);

    assert_eq!(one.site(index).unwrap(), other.site(index).unwrap());
  }
}

#[test]
fn the_ground_under_a_building_is_built_on_and_open_country_is_not() {
  let world = meridian();
  let land = Land::new(world.clone(), 1.0);
  let tile = world.manifest.tile_size_meters;
  let town = world
    .manifest
    .landmarks
    .iter()
    .position(|landmark| landmark.model == "town")
    .unwrap();
  let site = land.site(town).unwrap();
  let mut buildings = 0;

  for stood in &site.standings {
    if matches!(stood.subject, Subject::Building { .. }) {
      assert!(land.built_on(stood.x / tile, stood.z / tile, 0.0).unwrap());
      // The same place one whole map further east is the same place.
      let around = f64::from(world.manifest.width_tiles);

      assert!(
        land
          .built_on(stood.x / tile + around, stood.z / tile, 0.0)
          .unwrap()
      );
      buildings += 1;
    }
  }

  assert!(buildings >= 10, "{buildings} buildings in the first town");
  // Nothing is built in open country: at the first place of a coarse sweep of the map that
  // is further from every landmark than anything of a landmark stands from it.
  let (width, height) = (
    f64::from(world.manifest.width_tiles),
    f64::from(world.manifest.height_tiles),
  );
  let far_from_all = |x: f64, y: f64| {
    world.manifest.landmarks.iter().all(|landmark| {
      nearest_wrapped_delta(landmark.x, x, width)
        .hypot(nearest_wrapped_delta(landmark.y, y, height))
        > SITE_REACH / tile
    })
  };
  let (open_x, open_y) = (0..world.manifest.height_tiles)
    .step_by(SWEEP_TILES)
    .flat_map(|y| {
      (0..world.manifest.width_tiles)
        .step_by(SWEEP_TILES)
        .map(move |x| (f64::from(x) + 0.5, f64::from(y) + 0.5))
    })
    .find(|(x, y)| far_from_all(*x, *y))
    .unwrap();

  assert!(!land.built_on(open_x, open_y, 0.0).unwrap());
}

#[test]
fn a_villages_mill_stands_clear_of_it_and_its_sails_turn_about_their_shaft() {
  let world = meridian();
  let land = Land::new(world.clone(), 1.0);
  let tile = world.manifest.tile_size_meters;
  let mut mills = 0;

  for (index, landmark) in world.manifest.landmarks.iter().enumerate() {
    let site = land.site(index).unwrap();
    let Some(mill) = site
      .standings
      .iter()
      .find(|stood| is_building(stood, BuildingKind::Windmill))
    else {
      continue;
    };
    let off = (mill.x - landmark.x * tile).hypot(mill.z - landmark.y * tile);

    // Outside the village's wall (its corner is 46 m from its middle) by the sails' reach.
    assert!(
      off > 46.0 + models::MILL_SAIL_LENGTH,
      "{}: {off}",
      landmark.name
    );
    mills += 1;

    if mills > 1 {
      continue;
    }

    // The first mill's sails, as a part of their own.
    let movers = land.movers_near(mill.x / tile, mill.z / tile, 5.0).unwrap();
    let sails = movers
      .iter()
      .find(|mover| mover.motion == Motion::Sails)
      .unwrap();

    for level in &sails.chain.levels {
      assert!(level.triangle_count() > 0, "sails missing at a level");
    }

    // The copy of the mill nearest the place asked about: the same place, to within the
    // rounding of working out which copy that is.
    for (found, stood) in sails.place.iter().zip([mill.x, mill.y, mill.z]) {
      assert!((found - stood).abs() < 1e-6);
    }

    let (shut, turned) = (sails.loose(0.0), sails.loose(1.0));

    assert_eq!(shut.place, sails.place);
    assert_eq!(shut.turn, PlacedThing::turned_about_vertical(mill.turn));

    // Turned, the point on the shaft has not moved: where the part's origin went, plus
    // the pivot turned with the part, is where the pivot was.
    let was = sails.pivot.turned_y(mill.turn);
    let now = sails
      .pivot
      .turned_about(sails.axis, 1.0)
      .turned_y(mill.turn);
    let moved = Vec3::new(
      turned.place[0] - sails.place[0],
      turned.place[1] - sails.place[1],
      turned.place[2] - sails.place[2],
    );

    assert!((moved + now - was).length() < 1e-9);
    // A door of the mill is listed too, shut until someone opens it.
    assert!(
      movers
        .iter()
        .any(|mover| matches!(mover.motion, Motion::Door { .. }))
    );
  }

  assert!(mills >= 8, "{mills} mills");
}

#[test]
fn monuments_harbours_and_marked_points_stand_where_the_rules_put_them() {
  let world = meridian();
  let land = Land::new(world.clone(), 1.0);
  let tile = world.manifest.tile_size_meters;
  let sampler = world::WorldSampler::new(&world).unwrap();
  let (mut piers, mut lighthouses, mut monuments) = (0, 0, 0);
  let (mut harbours, mut lighthouse_sites) = (0, 0);

  for (index, landmark) in world.manifest.landmarks.iter().enumerate() {
    let site = land.site(index).unwrap();
    let has = |wanted: Monument| {
      site
        .standings
        .iter()
        .any(|stood| stood.subject == Subject::Monument(wanted))
    };

    match landmark.model.as_str() {
      "shrine" => assert!(has(Monument::Shrine)),
      "cave" => assert!(has(Monument::CaveMouth)),
      "ruins" => assert!(has(Monument::Ruins)),
      "menhir" => assert!(has(Monument::Menhir)),
      "waystone" => assert!(has(Monument::Waystone)),
      _ => {
        // A port the harbour rule finds a shore for has its pier there; one it finds none
        // for has none. A lighthouse stands only where its rule finds dry ground, and the
        // footing rule may still refuse that ground.
        let harbour = harbour_shore(&world.manifest, &sampler, landmark).is_some();
        let lighthouse_site = lighthouse_site(&world.manifest, &sampler, landmark).is_some();
        let lighthouse = site
          .standings
          .iter()
          .any(|stood| is_building(stood, BuildingKind::Lighthouse));

        assert_eq!(has(Monument::Pier), harbour, "{}", landmark.name);
        assert!(!lighthouse || lighthouse_site, "{}", landmark.name);
        harbours += usize::from(harbour);
        lighthouse_sites += usize::from(lighthouse_site);
        piers += usize::from(has(Monument::Pier));
        lighthouses += usize::from(lighthouse);

        continue;
      }
    }

    monuments += 1;
  }

  // Every monument the manifest lists was looked at, and the world has some of them.
  let listed = world
    .manifest
    .landmarks
    .iter()
    .filter(|landmark| MONUMENT_MODELS.contains(&landmark.model.as_str()))
    .count();

  assert_eq!(monuments, listed);
  assert!(monuments > 0);
  // The world has ports, and at least one lighthouse stands where its rule put one.
  assert!(
    harbours > 0 && piers == harbours,
    "{piers} piers at {harbours} harbours"
  );
  assert!(
    lighthouse_sites == 0 || lighthouses > 0,
    "{lighthouses} lighthouses at {lighthouse_sites} sites"
  );

  // The first village's chimneys and doors are marked on the map, near where it stands.
  let village = world
    .manifest
    .landmarks
    .iter()
    .position(|landmark| landmark.model == "village")
    .unwrap();
  let at = &world.manifest.landmarks[village];
  let markers = land.markers_near(at.x, at.y, 60.0).unwrap();

  assert!(
    markers
      .iter()
      .any(|marker| marker.kind == models::MarkerKind::Smoke)
  );
  assert!(
    markers
      .iter()
      .any(|marker| marker.kind == models::MarkerKind::Entrance)
  );

  for marker in &markers {
    assert!((marker.at[0] - at.x * tile).hypot(marker.at[2] - at.y * tile) <= 60.0);
  }
}
