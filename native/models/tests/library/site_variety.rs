//! Settlements' defences, and how settlements differ by seed and by climate.

use models::{BuildingKind, Site, SiteThing, YardItem};
use rules::interiors::climate::Climate;

use crate::building_plans::CLIMATES;
use crate::site_ground::{SITE_SEEDS, every_site};

/// The most two towers on one side of a wall stand apart, in metres. Same value as
/// `TOWER_SPACING_MOST` in `src/site/defences.rs`.
const TOWER_SPACING_MOST: f64 = 70.0;

#[test]
fn towers_stand_no_further_apart_than_a_bow_covers() {
  let mut sides = 0;

  for (name, site) in every_site() {
    let works: Vec<(f64, f64)> = site
      .buildings()
      .filter(|(plan, _)| matches!(plan.kind, BuildingKind::WallTower | BuildingKind::Gatehouse))
      .map(|(_, part)| (part.x, part.z))
      .collect();

    for part in &site.parts {
      let SiteThing::Wall(wall) = part.thing else {
        continue;
      };

      // A village's field wall has no towers; a toothed wall is a defence.
      if !wall.toothed {
        continue;
      }

      // Each side: the works whose middles lie on its line, in order along it.
      for (along_x, line) in [
        (true, -wall.half_depth),
        (true, wall.half_depth),
        (false, -wall.half_width),
        (false, wall.half_width),
      ] {
        let mut on_line: Vec<f64> = works
          .iter()
          .filter(|&&(x, z)| {
            let (across, half) = if along_x {
              (z, wall.half_width)
            } else {
              (x, wall.half_depth)
            };
            let along = if along_x { x } else { z };

            // A gatehouse stands a little out from its wall's line.
            (across - line).abs() < wall.thickness * 2.0 && along.abs() <= half + 1e-6
          })
          .map(|&(x, z)| if along_x { x } else { z })
          .collect();

        on_line.sort_by(f64::total_cmp);
        assert!(on_line.len() >= 2, "{name}: a side with no corner towers");

        for pair in on_line.windows(2) {
          assert!(
            pair[1] - pair[0] <= TOWER_SPACING_MOST + 1e-6,
            "{name}: two towers {:.1} m apart",
            pair[1] - pair[0]
          );
        }

        sides += 1;
      }
    }
  }

  assert!(
    sides >= 4 * 3 * SITE_SEEDS.len(),
    "only {sides} sides measured"
  );
}

#[test]
fn towns_differ_by_seed_in_their_plan_and_by_climate_in_how_they_build() {
  let cross_street = |site: &Site| {
    site
      .parts
      .iter()
      .filter_map(|part| match part.thing {
        SiteThing::Yard(YardItem::Paving { width, .. }) if width > site.width * 0.75 => {
          Some(part.z)
        }
        _ => None,
      })
      .next()
  };
  let church_side = |site: &Site| {
    site
      .buildings()
      .find(|(plan, _)| plan.kind == BuildingKind::Chapel)
      .map(|(_, part)| part.x.signum())
  };
  let towns: Vec<Site> = SITE_SEEDS
    .into_iter()
    .map(|seed| Site::town(seed, Climate::Temperate))
    .collect();
  let mut streets: Vec<f64> = towns.iter().filter_map(cross_street).collect();
  let west = towns
    .iter()
    .filter(|town| church_side(town) == Some(-1.0))
    .count();

  streets.sort_by(f64::total_cmp);
  streets.dedup();
  assert!(
    streets.len() >= 3,
    "the market lies in {} places over {} towns",
    streets.len(),
    towns.len()
  );
  assert!(
    west >= 3 && west + 3 <= towns.len(),
    "the church is west of the hall in {west} of {} towns",
    towns.len()
  );

  // The market is a square in some towns and a widened street in others, and the
  // built-up quarter (the side with two back lanes) is east in some and west in
  // others.
  let market_width = |site: &Site| {
    site
      .parts
      .iter()
      .filter_map(|part| match part.thing {
        SiteThing::Yard(YardItem::Paving { width, depth, .. })
          if part.x.abs() < 1e-6 && width > 10.0 && width < site.width * 0.75 && depth > 20.0 =>
        {
          Some(width.round())
        }
        _ => None,
      })
      .fold(0.0, f64::max)
  };
  let lanes_east = |site: &Site| {
    site
      .parts
      .iter()
      .filter(|part| {
        matches!(part.thing, SiteThing::Yard(YardItem::Paving { width, depth, .. })
          if part.x > 15.0 && width < 3.5 && depth > 20.0)
      })
      .count()
  };
  let squares = towns
    .iter()
    .filter(|town| market_width(town) > 20.0)
    .count();
  let built_up_east = towns.iter().filter(|town| lanes_east(town) >= 2).count();

  assert!(
    squares >= 3 && squares + 3 <= towns.len(),
    "{squares} of {} towns have a market square, the rest a market street",
    towns.len()
  );
  assert!(
    built_up_east >= 3 && built_up_east + 3 <= towns.len(),
    "the built-up quarter is east in {built_up_east} of {} towns",
    towns.len()
  );

  // By climate: what the houses are built and roofed with, and the flat roofs of dry
  // country.
  let built = |climate| {
    let town = Site::town(733, climate);
    let house = town
      .buildings()
      .find(|(plan, _)| plan.kind == BuildingKind::RowHouse)
      .map(|(plan, _)| (plan.materials.build, plan.roof.cover, plan.roof.form));

    house.expect("a town has row houses")
  };
  let mut ways: Vec<String> = CLIMATES
    .into_iter()
    .map(|climate| format!("{:?}", built(climate)))
    .collect();

  ways.sort();
  ways.dedup();
  // The north and the snow both build in logs under boards; the rest differ.
  assert!(
    ways.len() >= 3,
    "the five climates build their towns in only {} ways",
    ways.len()
  );
  assert!(
    matches!(built(Climate::Arid).2, models::RoofForm::Flat),
    "dry country roofs flat"
  );
}

#[test]
fn laying_a_settlement_out_builds_no_mesh() {
  // What is built is a model, a fabric or a chain of levels. The files that lay
  // settlements out may call for none of them, so that no level of detail redrawn
  // can move or drop anything in a layout: a building's ground is its plan's, and
  // everything else's is written down in `yard_ground.rs`, whose own tests hold each
  // figure to its model. `site.rs`, `site_outdoors.rs` and `curtain_wall.rs` are what
  // builds a settlement's own model and are not part of laying one out.
  let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/site");
  let builders = ["site.rs", "site_outdoors.rs", "curtain_wall.rs"];
  let mut read = 0;

  for entry in std::fs::read_dir(&folder).expect("the site folder") {
    let path = entry.expect("a file of the site folder").path();
    let name = path
      .file_name()
      .and_then(|name| name.to_str())
      .expect("a file name")
      .to_owned();

    if builders.contains(&name.as_str()) {
      continue;
    }

    let text = std::fs::read_to_string(&path).expect("a source file");
    // The table's own tests build models to hold its figures to them.
    let code = text.split("#[cfg(test)]").next().unwrap_or("");

    for call in [".model(", ".fabric(", ".lods(", ".contents("] {
      assert!(
        !code.contains(call),
        "{name} builds a mesh ({call}) to lay a settlement out"
      );
    }

    read += 1;
  }

  assert!(read >= 25, "only {read} files of the site folder read");
}
