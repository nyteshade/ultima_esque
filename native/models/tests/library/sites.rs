//! Settlements: laid out at true scale, nothing in anything else, every door reachable.

use models::{
  BuildingKind, Collider, Detail, Lod, MarkerKind, Modelled, Site, SiteKind, SiteThing,
  WALKER_RADIUS,
};
use rules::interiors::climate::Climate;

use crate::building_plans::{CLIMATES, SEEDS};
use crate::support::{assert_sound, real, whole};

/// Spacing of the points a settlement's ground is walked at, in metres: the narrowest
/// way between two things is a metre, less a walker's 0.84 m, which leaves 0.16.
const STEP: f64 = 0.15;

/// The share of the points of a settlement's ground, as a grid of `STEP`, that can be
/// walked to from `from`, and whether each of `wanted` was reached.
fn walked(
  site: &Site,
  colliders: &[Collider],
  from: (f64, f64),
  wanted: &[(f64, f64)],
) -> Vec<bool> {
  let (half_width, half_depth) = (site.width / 2.0 + 6.0, site.depth / 2.0 + 6.0);
  let columns = whole(half_width * 2.0 / STEP);
  let rows = whole(half_depth * 2.0 / STEP);
  let point = |column: usize, row: usize| {
    (
      -half_width + (real(column) + 0.5) * STEP,
      -half_depth + (real(row) + 0.5) * STEP,
    )
  };
  let cell = |x: f64, z: f64| {
    whole((x + half_width) / STEP).min(columns - 1)
      + whole((z + half_depth) / STEP).min(rows - 1) * columns
  };
  let mut open = vec![true; columns * rows];

  for collider in colliders {
    let (half_x, half_z) = collider.half_extent();
    let span = |middle: f64, half: f64, low: f64, count: usize| {
      let from = whole((middle - half - WALKER_RADIUS - low) / STEP);
      let to = whole(((middle + half + WALKER_RADIUS - low) / STEP).ceil()).min(count);

      from.min(to)..to
    };

    for row in span(collider.z, half_z, -half_depth, rows) {
      for column in span(collider.x, half_x, -half_width, columns) {
        let (x, z) = point(column, row);

        if collider.base < 1.0 && collider.blocks(x, z, WALKER_RADIUS) {
          open[row * columns + column] = false;
        }
      }
    }
  }

  let mut reached = vec![false; open.len()];
  let mut queue = vec![cell(from.0, from.1)];

  reached[queue[0]] = open[queue[0]];

  while let Some(at) = queue.pop() {
    let (column, row) = (at % columns, at / columns);
    let near = [
      (column > 0).then(|| at - 1),
      (column + 1 < columns).then(|| at + 1),
      (row > 0).then(|| at - columns),
      (row + 1 < rows).then(|| at + columns),
    ];

    for next in near.into_iter().flatten() {
      if reached[at] && open[next] && !reached[next] {
        reached[next] = true;
        queue.push(next);
      }
    }
  }

  wanted.iter().map(|&(x, z)| reached[cell(x, z)]).collect()
}

/// Every settlement the sweeps below go over.
fn every_site() -> Vec<(String, Site)> {
  let mut sites = Vec::new();

  for seed in SEEDS {
    for climate in CLIMATES {
      sites.push((
        format!("village seed {seed} in {}", climate.id()),
        Site::village(seed, climate),
      ));
      sites.push((
        format!("town seed {seed} in {}", climate.id()),
        Site::town(seed, climate),
      ));
    }

    sites.push((format!("keep seed {seed}"), Site::keep(seed)));
    sites.push((format!("citadel seed {seed}"), Site::citadel(seed)));
    sites.push((format!("harbour seed {seed}"), Site::harbour(seed)));
  }

  sites
}

#[test]
fn every_door_in_a_settlement_can_be_walked_to_from_outside_its_gate() {
  let (mut doors, mut sites) = (0, 0);

  for (name, site) in every_site() {
    // The middle level has every wall and every piece of furniture's outline, and is
    // quicker to build than the near one.
    let model = site.model(Detail::stock(Lod::Far));
    let outside: Vec<(f64, f64)> = model
      .markers
      .iter()
      .filter(|marker| marker.kind == MarkerKind::Entrance)
      .map(|marker| (marker.at.x, marker.at.z))
      .collect();
    // Outside the gate: beyond the south side, on the middle line.
    let from = if site.kind == SiteKind::Harbour {
      (0.0, -12.0)
    } else {
      (0.0, site.depth / 2.0 + 5.0)
    };
    let reached = walked(&site, &model.colliders, from, &outside);

    assert!(!outside.is_empty(), "{name}: no doors");

    for (at, &(x, z)) in outside.iter().enumerate() {
      assert!(
        reached[at],
        "{name}: the door at {x:.1},{z:.1} cannot be walked to from the gate"
      );
      doors += 1;
    }

    sites += 1;
  }

  assert_eq!(sites, 7 * 13, "settlements walked");
  assert!(doors > 1_000, "only {doors} doors were walked to");
}

#[test]
fn settlements_are_laid_out_at_true_scale_with_room_for_everything() {
  let mut checked = 0;

  for (name, site) in every_site() {
    let buildings: Vec<_> = site.buildings().collect();
    let (across, down) = site.tiles();

    // A settlement is many tiles across: the one tile the world file gives it is the
    // browser version's doll's-house scale.
    assert!(across >= 3 && down >= 3, "{name}: {across} x {down} tiles");

    for (plan, part) in &buildings {
      let (half_x, half_z) = plan.footprint.half_extent();
      let reach = half_x.hypot(half_z);

      assert!(
        plan.faults().is_empty(),
        "{name}: a building's plan has faults"
      );

      // Buildings that are not part of the wall stand inside it.
      if !matches!(plan.kind, BuildingKind::Gatehouse | BuildingKind::WallTower) {
        assert!(
          part.x.abs() + half_x.min(half_z) < site.width / 2.0
            && part.z.abs() + half_x.min(half_z) < site.depth / 2.0,
          "{name}: a {} stands outside the wall",
          plan.kind.name()
        );
      }

      // No two buildings' outlines meet.
      for (other, other_part) in &buildings {
        let (other_x, other_z) = other.footprint.half_extent();
        let apart = (part.x - other_part.x).hypot(part.z - other_part.z);

        if !std::ptr::eq(*plan, *other) && apart < reach + other_x.hypot(other_z) {
          let mine = Collider::rect(0.0, 0.0, half_x, half_z, 1.0)
            .placed(part.turn, models::Vec3::new(part.x, 0.0, part.z));
          let theirs = Collider::rect(0.0, 0.0, other_x, other_z, 1.0).placed(
            other_part.turn,
            models::Vec3::new(other_part.x, 0.0, other_part.z),
          );
          let walled = matches!(plan.kind, BuildingKind::Gatehouse | BuildingKind::WallTower)
            || matches!(
              other.kind,
              BuildingKind::Gatehouse | BuildingKind::WallTower
            );

          assert!(
            walled || !mine.intrudes(&theirs, 1e-3),
            "{name}: two buildings stand in each other"
          );
        }
      }
    }

    match site.kind {
      SiteKind::Village => assert!(
        (3..=6).contains(&buildings.len()),
        "{name}: {} cottages",
        buildings.len()
      ),
      SiteKind::Town => assert!(
        buildings.len() >= 14,
        "{name}: only {} buildings",
        buildings.len()
      ),
      SiteKind::Keep => assert_eq!(buildings.len(), 10, "{name}: buildings"),
      SiteKind::Citadel => assert_eq!(buildings.len(), 14, "{name}: buildings"),
      SiteKind::Harbour => assert_eq!(buildings.len(), 2, "{name}: sheds"),
    }

    assert!(
      site
        .parts
        .iter()
        .any(|part| matches!(part.thing, SiteThing::Wall(_)))
        || site.kind == SiteKind::Harbour
    );
    checked += 1;
  }

  assert_eq!(checked, 7 * 13, "settlements checked");
}

#[test]
fn every_settlement_is_a_sound_mesh_at_every_level_and_the_same_from_the_same_seed() {
  for kind in SiteKind::ALL {
    let site = Site::of(kind, 733);
    let chain = site.lods(1.0);
    let counts = chain.triangle_counts();

    for lod in Lod::ALL {
      assert_sound(&format!("{} at {lod:?}", kind.name()), chain.level(lod));
    }

    assert!(
      counts.windows(2).all(|pair| pair[0] >= pair[1]) && counts[0] > counts[3] * 10,
      "{}: triangle counts {counts:?}",
      kind.name()
    );
    assert_eq!(site, Site::of(kind, 733), "{}: the same seed", kind.name());
  }

  assert_ne!(
    Site::village(1, Climate::Temperate),
    Site::village(2, Climate::Temperate)
  );
}
