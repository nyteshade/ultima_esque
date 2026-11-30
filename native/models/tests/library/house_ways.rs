//! A settlement's houses are not all one front: each plot picks its walls from the ways its
//! country builds, under the settlement's own roofing, and the floors under their roofs
//! are a surface of their own that rain never wets.

use models::{BuildingKind, BuildingPlan, BuildingStyle, Surface, WallBuild, YardItem, house_way};
use rules::interiors::climate::Climate;

use crate::building_plans::CLIMATES;
use crate::site_ground::every_site;

/// Plots tried for each settlement's way of building.
const PLOTS: u32 = 400;

/// The walls (how built, and their colour as its channels' bits) of the row and town
/// houses of every town of `climate` the sweep lays out.
fn fronts(climate: Climate) -> Vec<(WallBuild, [u64; 3])> {
  every_site()
    .iter()
    .filter(|(name, _)| name.starts_with("town") && name.ends_with(climate.id()))
    .flat_map(|(_, site)| site.buildings())
    .filter(|(plan, _)| matches!(plan.kind, BuildingKind::RowHouse | BuildingKind::TownHouse))
    .map(|(plan, _)| {
      (
        plan.materials.build,
        plan.materials.wall.color.map(f64::to_bits),
      )
    })
    .collect()
}

#[test]
fn a_temperate_towns_houses_are_framed_and_limewashed_in_several_colours_and_some_are_brick() {
  let fronts = fronts(Climate::Temperate);
  let framed = fronts
    .iter()
    .filter(|(build, _)| *build == WallBuild::Framed)
    .count();
  let brick = fronts
    .iter()
    .filter(|(build, _)| *build == WallBuild::Brick)
    .count();
  let mut colours: Vec<[u64; 3]> = fronts.iter().map(|(_, colour)| *colour).collect();

  colours.sort_unstable();
  colours.dedup();

  assert!(fronts.len() >= 100, "only {} houses swept", fronts.len());
  assert!(
    framed * 2 >= fronts.len(),
    "{framed} of {} framed",
    fronts.len()
  );
  assert!(
    brick * 20 >= fronts.len(),
    "{brick} of {} brick",
    fronts.len()
  );
  assert!(
    colours.len() >= 8,
    "the fronts come in {} colours",
    colours.len()
  );
}

#[test]
fn brick_is_built_only_where_tile_is_fired_and_the_north_builds_in_logs() {
  for climate in CLIMATES {
    for (build, _) in fronts(climate) {
      assert!(
        build != WallBuild::Brick || climate == Climate::Temperate,
        "brick in {}",
        climate.id()
      );

      if matches!(climate, Climate::Boreal | Climate::Cold) {
        assert_eq!(build, WallBuild::Timber, "{}", climate.id());
      }
    }
  }

  for seed in 0..PLOTS {
    for climate in CLIMATES {
      let settlement = BuildingStyle::of_climate(climate, seed);
      let house = house_way(&settlement, climate, seed.wrapping_mul(7919));

      assert_eq!(
        house.cover, settlement.cover,
        "the roofing is the settlement's"
      );
      assert_eq!(house.roof, settlement.roof, "and so is its shade");
      assert_eq!(house.flat, settlement.flat);
      assert!(
        house.build != WallBuild::Brick || settlement.cover == Surface::Tile,
        "brick under {:?}",
        settlement.cover
      );
    }
  }
}

#[test]
fn every_way_a_house_is_built_gives_a_sound_plan() {
  let mut plans = 0;

  for seed in 0..PLOTS / 10 {
    for climate in CLIMATES {
      let settlement = BuildingStyle::of_climate(climate, seed);
      let house = house_way(&settlement, climate, seed);

      for kind in [
        BuildingKind::RowHouse,
        BuildingKind::TownHouse,
        BuildingKind::Cottage,
      ] {
        let plan = BuildingPlan::of(kind, seed, &house);
        let faults = plan.faults();

        assert!(faults.is_empty(), "{kind:?} {house:?}: {faults:?}");
        plans += 1;
      }
    }
  }

  assert_eq!(plans, 40 * CLIMATES.len() * 3);
}

#[test]
fn floors_under_a_roof_are_their_own_surface_and_rain_wets_the_street_not_them() {
  for surface in [Surface::FlagFloor, Surface::BoardFloor] {
    assert!(!surface.wets_in_rain(), "{surface:?}");
    assert!(surface.drawn_as().wets_in_rain() || surface.drawn_as() == Surface::Planking);
  }

  assert_eq!(Surface::FlagFloor.drawn_as(), Surface::Stone);
  assert_eq!(Surface::BoardFloor.drawn_as(), Surface::Planking);

  // A street's flags are stone, which rain wets.
  let mut paving = 0;

  for (name, site) in every_site() {
    for part in &site.parts {
      if let models::SiteThing::Yard(item @ YardItem::Paving { .. }) = &part.thing {
        let model = models::Modelled::model(item, models::Detail::new(models::Lod::Near, 1.0));

        assert!(
          model
            .solid
            .vertices
            .iter()
            .all(|vertex| vertex.surface.wets_in_rain()),
          "{name}: paving that rain does not wet"
        );
        paving += 1;

        break;
      }
    }
  }

  assert!(paving >= 10, "only {paving} settlements' paving looked at");

  // Every house's ground floor is laid in a floor surface, never in the street's stone.
  for climate in CLIMATES {
    let plan = BuildingPlan::of(
      BuildingKind::Cottage,
      1,
      &BuildingStyle::of_climate(climate, 1),
    );

    assert!(
      matches!(
        plan.materials.floor.surface,
        Surface::FlagFloor | Surface::BoardFloor
      ),
      "{climate:?}"
    );
    assert_eq!(plan.materials.boards.surface, Surface::BoardFloor);
  }
}
