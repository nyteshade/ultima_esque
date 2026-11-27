//! Settlements' layouts: nothing stands in anything else, every door's ground is clear,
//! and everything is inside the wall.

use models::{
  BuildingKind, DOOR_APPROACH, Detail, Footprint, Lod, SiteKind, SiteThing, Vec3, YardItem,
};

use crate::site_ground::{Boxes, Ground, SITES_SWEPT, Stood, every_site};

/// The least gap between the walls of two buildings, in metres: a way for a walker.
/// Same value as `WAY_BETWEEN` in `src/site/site_builder.rs`.
const WAY_BETWEEN: f64 = 1.0;

/// How far two outlines may overlap before it counts, in metres.
const TOUCHING: f64 = 1e-3;

/// How far the boxes of two things may overlap where one of them is not a building,
/// in metres: a yard thing's box is measured here from its model at one level, and
/// its levels are drawn to within a few centimetres of each other.
const LEVEL_SLACK: f64 = 0.03;

/// The ground kept clear before a door: its width and how far beyond where someone
/// stands before going in it reaches, in metres. Same values as `DOOR_WIDTH_KEPT` and
/// `DOOR_GROUND` in `src/site/apron.rs`.
const APRON: (f64, f64) = (4.0, 1.5);

/// Spacing of the points the ground before a door is tried at, in metres: a hand's
/// breadth finer than the thinnest thing that stands in a yard, a fence's 0.14 m.
const APRON_STEP: f64 = 0.1;

/// True when `ring` is a bench or a guard built round the trunk of the tree `tree`.
fn round_a_tree(ring: &Stood<'_>, tree: &Stood<'_>) -> bool {
  matches!(
    ring.part.thing,
    SiteThing::Yard(YardItem::TreeBench | YardItem::TreeGuard)
  ) && matches!(tree.part.thing, SiteThing::Prop(_))
    && ring.part.x == tree.part.x
    && ring.part.z == tree.part.z
}

#[test]
fn nothing_in_a_settlement_stands_in_anything_else() {
  let mut boxes = Boxes::default();
  let (mut pairs, mut shared_walls, mut swept) = (0_usize, 0_usize, 0);

  for (name, site) in every_site() {
    let stood = boxes.stood(site);

    for (at, one) in stood.iter().enumerate() {
      for other in stood.iter().skip(at + 1) {
        let gap = one.ground.apart(&other.ground);

        pairs += 1;

        match (one.plan, other.plan) {
          // The works of one wall are built into each other.
          (Some(_), Some(_)) if one.is_wall_work() && other.is_wall_work() => {}
          (Some(_), Some(_)) if one.is_row_house() && other.is_row_house() => {
            // Wall to wall exactly, or a way apart: never a slit, never an overlap.
            assert!(
              gap.abs() <= TOUCHING || gap >= WAY_BETWEEN - TOUCHING,
              "{name}: {} and {} stand {gap:.3} m apart",
              one.name,
              other.name
            );
            shared_walls += usize::from(gap.abs() <= TOUCHING);
          }
          (Some(_), Some(_)) => assert!(
            gap >= WAY_BETWEEN - TOUCHING,
            "{name}: {} and {} stand {gap:.3} m apart",
            one.name,
            other.name
          ),
          // A bench or a guard built round a tree stands round its trunk.
          _ if round_a_tree(one, other) || round_a_tree(other, one) => {}
          _ => assert!(
            gap >= -LEVEL_SLACK,
            "{name}: {} and {} overlap by {:.3} m",
            one.name,
            other.name,
            -gap
          ),
        }
      }
    }

    swept += 1;
  }

  assert_eq!(swept, SITES_SWEPT, "settlements swept");
  assert!(pairs > 1_000_000, "only {pairs} pairs of things compared");
  assert!(
    shared_walls > 1_000,
    "only {shared_walls} party walls among the towns' row houses"
  );
}

#[test]
fn the_roofs_of_two_buildings_never_meet_but_over_a_party_wall() {
  let horizon = Detail::stock(Lod::Horizon);
  let mut pairs = 0_usize;

  // One town, one village and each castle: a roof is the fabric's, so every building
  // of these is built at its coarsest.
  for (name, site) in every_site().iter().take(13) {
    let roofs: Vec<_> = site
      .buildings()
      .filter(|(plan, _)| !matches!(plan.kind, BuildingKind::Gatehouse | BuildingKind::WallTower))
      .filter_map(|(plan, part)| {
        let bounds = plan.fabric(horizon).bounds()?;
        let turned = models::Collider::rect(
          f64::midpoint(bounds.min[0], bounds.max[0]),
          f64::midpoint(bounds.min[2], bounds.max[2]),
          (bounds.max[0] - bounds.min[0]) / 2.0,
          (bounds.max[2] - bounds.min[2]) / 2.0,
          0.0,
        )
        .placed(part.turn, Vec3::new(part.x, 0.0, part.z));
        let (half_x, half_z) = turned.half_extent();

        Some((
          plan.kind,
          Ground::Rect(
            turned.x - half_x,
            turned.x + half_x,
            turned.z - half_z,
            turned.z + half_z,
          ),
        ))
      })
      .collect();

    for (at, (kind, roof)) in roofs.iter().enumerate() {
      for (other_kind, other) in roofs.iter().skip(at + 1) {
        let in_a_row = *kind == BuildingKind::RowHouse && *other_kind == BuildingKind::RowHouse;

        pairs += 1;
        assert!(
          in_a_row || roof.apart(other) >= -TOUCHING,
          "{name}: the roofs of a {} and a {} overlap by {:.2} m",
          kind.name(),
          other_kind.name(),
          -roof.apart(other)
        );
      }
    }
  }

  assert!(pairs > 2_000, "only {pairs} pairs of roofs compared");
}

#[test]
fn the_ground_before_every_door_in_a_settlement_is_clear() {
  let mut boxes = Boxes::default();
  let (mut doors, mut swept) = (0_usize, 0);

  for (name, site) in every_site() {
    let stood = boxes.stood(site);

    for (plan, part) in site.buildings() {
      let (half_x, half_z) = plan.footprint.half_extent();

      for opening in plan.entrances() {
        let frame = plan
          .opening_frame(opening)
          .expect("an entrance has a frame");
        let (_, ahead) = plan.opening_reach(opening);
        let reach = DOOR_APPROACH + APRON.1;
        let mut across = -APRON.0 / 2.0;

        while across <= APRON.0 / 2.0 {
          // From the wall's outside face out to the end of the kept ground.
          let mut out = ahead + APRON_STEP;

          while out <= reach {
            let local = frame.origin + frame.x * across + frame.z * out;
            // The ground kept is no wider than the door's own wall.
            let beside = matches!(plan.footprint, Footprint::Rect { .. })
              && ((frame.z.z.abs() > 0.5 && local.x.abs() > half_x)
                || (frame.z.x.abs() > 0.5 && local.z.abs() > half_z));
            let placed = Vec3::new(local.x, 0.0, local.z).turned_y(part.turn);
            let (x, z) = (part.x + placed.x, part.z + placed.z);

            if !beside {
              for other in &stood {
                // A gatehouse's flanking towers are let into its sides.
                let same_work = other.is_wall_work()
                  && matches!(plan.kind, BuildingKind::Gatehouse | BuildingKind::WallTower);

                assert!(
                  std::ptr::eq(other.part, part)
                    || same_work
                    || !other.ground.holds(x, z, LEVEL_SLACK),
                  "{name}: {} stands on the ground before a door of the {} at {:.1},{:.1}",
                  other.name,
                  plan.kind.name(),
                  part.x,
                  part.z
                );
              }
            }

            out += APRON_STEP;
          }

          across += APRON_STEP;
        }

        doors += 1;
      }
    }

    swept += 1;
  }

  assert_eq!(swept, SITES_SWEPT, "settlements swept");
  assert!(doors > 7_000, "only {doors} doors tried");
}

#[test]
fn everything_in_a_walled_settlement_is_inside_its_wall_and_its_plans_are_sound() {
  let mut boxes = Boxes::default();
  let mut checked = 0;

  for (name, site) in every_site() {
    let (across, down) = site.tiles();
    let stood = boxes.stood(site);
    let walls: Vec<_> = site
      .parts
      .iter()
      .filter_map(|part| match &part.thing {
        SiteThing::Wall(wall) => Some(*wall),
        _ => None,
      })
      .collect();

    // A settlement is many tiles across: the one tile the world file gives it is the
    // browser version's doll's-house scale.
    assert!(across >= 3 && down >= 3, "{name}: {across} x {down} tiles");
    assert_eq!(
      walls.is_empty(),
      site.kind == SiteKind::Harbour,
      "{name}: walls"
    );
    // The game's footprint table reads the first wall as the outer one.
    assert!(
      walls.first().is_none_or(|wall| {
        wall.half_width * 2.0 == site.width && wall.half_depth * 2.0 == site.depth
      }),
      "{name}: its first wall is not the one round the whole place"
    );

    for one in &stood {
      if let Some(plan) = one.plan {
        assert!(plan.faults().is_empty(), "{name}: {} has faults", one.name);
      }

      if one.is_wall_work() {
        continue;
      }

      let whole = Ground::Rect(
        -site.width / 2.0,
        site.width / 2.0,
        -site.depth / 2.0,
        site.depth / 2.0,
      );

      assert!(
        matches!((one.ground, whole), (Ground::Rect(west, east, north, south), Ground::Rect(w, e, n, s))
          if west >= w && east <= e && north >= n && south <= s),
        "{name}: {} is not inside the settlement's ground",
        one.name
      );

      for wall in &walls {
        for stretch in wall.colliders() {
          let (half_x, half_z) = stretch.half_extent();
          let stone = Ground::Rect(
            stretch.x - half_x,
            stretch.x + half_x,
            stretch.z - half_z,
            stretch.z + half_z,
          );

          assert!(
            one.ground.apart(&stone) >= -TOUCHING,
            "{name}: {} stands in the wall",
            one.name
          );
        }
      }
    }

    checked += 1;
  }

  assert_eq!(checked, SITES_SWEPT, "settlements checked");
}
