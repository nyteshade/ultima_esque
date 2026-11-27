//! Every kind of building, over seeds and climates: the plan can be built and used, the
//! meshes are sound, and the sizes are those of real buildings.

use models::{
  BuildingKind, BuildingPlan, BuildingStyle, Detail, DoorSize, Fill, Footprint, Lod, Modelled,
  RoofForm, RoomUse, WALKER_RADIUS,
};
use rules::interiors::climate::Climate;

use crate::support::assert_sound;

/// How many kinds of building there are.
const KINDS: usize = BuildingKind::ALL.len();

/// Seeds tried for each kind. The same list as `SEEDS` in `tests/entering-places.test.mjs`.
pub(crate) const SEEDS: [u32; 7] = [1, 2, 3, 733, 1234, 99_991, 2_147_483_647];

/// Every climate a settlement can be built for.
pub(crate) const CLIMATES: [Climate; 5] = [
  Climate::Temperate,
  Climate::Arid,
  Climate::Boreal,
  Climate::Cold,
  Climate::Tropic,
];

/// Every plan the sweeps below go over: each kind, for each seed, in its usual style and
/// in each climate's.
pub(crate) fn every_plan() -> Vec<(String, BuildingPlan)> {
  let mut plans = Vec::new();

  for kind in BuildingKind::ALL {
    for seed in SEEDS {
      let usual = BuildingPlan::usual_style(kind);

      plans.push((
        format!("{} seed {seed}", kind.name()),
        BuildingPlan::of(kind, seed, &usual),
      ));

      for climate in CLIMATES {
        let style = BuildingStyle::of_climate(climate, seed);

        plans.push((
          format!("{} seed {seed} in {}", kind.name(), climate.id()),
          BuildingPlan::of(kind, seed, &style),
        ));
      }
    }
  }

  plans
}

#[test]
fn every_plan_can_be_built_and_used() {
  let plans = every_plan();

  for (name, plan) in &plans {
    let faults = plan.faults();

    assert!(faults.is_empty(), "{name}: {faults:?}");
  }

  assert_eq!(plans.len(), KINDS * 7 * 6, "plans checked");
}

#[test]
fn whoever_enters_a_building_can_walk_to_most_of_every_floor_from_where_they_appear() {
  let (mut floors, mut entered) = (0, 0);

  for (name, plan) in every_plan() {
    for storey in 0..plan.storeys.len() {
      let room = plan.standing_room(storey);
      let arrivals = plan.arrivals(storey);

      // Only a top floor no stair reaches may have nowhere to arrive at; none here has.
      assert!(
        !arrivals.is_empty(),
        "{name}: nobody can arrive on storey {storey}"
      );

      for &(x, z) in &arrivals {
        let walk = room.walk_from(x, z);

        assert!(
          !room.blocked(x, z),
          "{name}: something solid at {x},{z} on storey {storey}"
        );
        assert!(
          walk.share > 0.9,
          "{name}: only {:.3} of storey {storey} can be walked to from {x},{z}",
          walk.share
        );

        for &(other_x, other_z) in &arrivals {
          assert!(
            walk.reaches(other_x, other_z),
            "{name}: no way between the arrivals on storey {storey}"
          );
        }

        entered += 1;
      }

      floors += 1;
    }
  }

  assert!(floors >= KINDS * 7 * 6, "only {floors} floors were walked");
  assert!(entered >= floors, "only {entered} arrivals were tried");
}

#[test]
fn furniture_stands_clear_of_walls_of_doorways_and_of_other_furniture() {
  let mut pieces = 0;

  for (name, plan) in every_plan() {
    for storey in 0..plan.storeys.len() {
      let fixed = plan.fixed_colliders(storey);
      let all = plan.colliders(storey);
      let furniture = &all[fixed.len()..];
      let room = plan.standing_room(storey);

      for (at, piece) in furniture.iter().enumerate() {
        assert!(
          !fixed.iter().any(|wall| piece.intrudes(wall, 1e-3)),
          "{name}: a piece on storey {storey} stands in a wall or a stair"
        );
        assert!(
          !furniture[at + 1..]
            .iter()
            .any(|other| piece.intrudes(other, 1e-3)),
          "{name}: two pieces on storey {storey} stand in each other"
        );
        pieces += 1;
      }

      // The way through every door is open to a walker, from one side to the other.
      for opening in plan
        .openings
        .iter()
        .filter(|o| o.storey == storey && o.is_way_through())
      {
        let frame = plan
          .opening_frame(opening)
          .expect("a frame for every opening");
        let (behind, _) = plan.opening_reach(opening);

        for step in 0..=10 {
          let inside = frame.point(models::Vec3::Z * -(behind + f64::from(step) * 0.1));
          let within = match plan.footprint {
            Footprint::Rect { .. } => step >= 5,
            Footprint::Round { .. } => step >= 6,
          };

          // Past a walker's own radius from the wall's inside face, nothing may be in the way.
          if within {
            assert!(
              !room.blocked(inside.x, inside.z),
              "{name}: the doorway at {} on storey {storey} is blocked {} m in",
              opening.along,
              f64::from(step) * 0.1
            );
          }
        }
      }
    }
  }

  assert!(
    pieces > 5_000,
    "only {pieces} pieces of furniture were checked"
  );
}

#[test]
fn every_building_is_a_sound_mesh_at_every_level_and_cheaper_from_farther_off() {
  let mut built = 0;

  for kind in BuildingKind::ALL {
    for (seed, climate) in [
      (1, Climate::Temperate),
      (733, Climate::Arid),
      (99_991, Climate::Cold),
    ] {
      let plan = BuildingPlan::of(kind, seed, &BuildingStyle::of_climate(climate, seed));
      let chain = plan.lods(1.0);
      let counts = chain.triangle_counts();

      for lod in Lod::ALL {
        assert_sound(
          &format!("{} seed {seed} at {lod:?}", kind.name()),
          chain.level(lod),
        );
      }

      assert!(
        counts.windows(2).all(|pair| pair[0] >= pair[1]) && counts[0] > counts[3] && counts[3] > 0,
        "{} seed {seed}: triangle counts {counts:?} do not fall with distance",
        kind.name()
      );
      assert_sound(
        &format!("{} fabric", kind.name()),
        &plan.fabric(Detail::stock(Lod::Near)),
      );
      assert_sound(
        &format!("{} contents", kind.name()),
        &plan.contents(Detail::stock(Lod::Near)),
      );
      built += 1;
    }
  }

  assert_eq!(built, KINDS * 3, "buildings built at every level");
}

#[test]
fn the_same_seed_gives_the_same_building_and_another_seed_another_cottage() {
  let style = BuildingStyle::VILLAGE;
  let detail = Detail::stock(Lod::Near);

  for kind in BuildingKind::ALL {
    let (first, second) = (
      BuildingPlan::of(kind, 733, &style),
      BuildingPlan::of(kind, 733, &style),
    );

    assert_eq!(first, second, "{}: the plan", kind.name());
    assert_eq!(
      first.model(detail),
      second.model(detail),
      "{}: the mesh",
      kind.name()
    );
  }

  assert_ne!(
    BuildingPlan::of(BuildingKind::Cottage, 1, &style),
    BuildingPlan::of(BuildingKind::Cottage, 2, &style)
  );
}

#[test]
fn buildings_are_the_size_of_real_ones() {
  let mut checked = 0;

  for (name, plan) in every_plan() {
    // Storeys between a low cottage's 2.4 m and a throne hall's 10 m; a garret or a hay
    // loft half in the roof has side walls from 0.9 m.
    for (storey, &height) in plan.storeys.iter().enumerate() {
      let in_the_roof = plan.rooms.iter().any(|room| {
        room.storey == storey && matches!(room.purpose, RoomUse::Garret | RoomUse::HayLoft)
      });
      let least = if in_the_roof { 0.9 } else { 2.4 };

      assert!(
        (least..=10.0).contains(&height),
        "{name}: storey {storey} is {height} m"
      );
    }
    // Walls from boards on a frame to a keep's.
    assert!(
      (0.2..=2.0).contains(&plan.wall_thickness),
      "{name}: wall thickness"
    );

    for opening in &plan.openings {
      if let Fill::Door(size) = &opening.fill {
        // A leaf a person fits through and a hinge can carry.
        assert!(
          (0.75..=1.5).contains(&size.leaf_width),
          "{name}: leaf width"
        );
        assert!(
          (1.8..=3.2).contains(&size.leaf_height),
          "{name}: leaf height"
        );
        assert!(
          size.clear_width() > WALKER_RADIUS * 2.0,
          "{name}: a walker fits the door"
        );
      }
    }

    if plan.kind == BuildingKind::Cottage {
      let Footprint::Rect { width, depth } = plan.footprint else {
        panic!("{name}: a cottage is rectangular");
      };

      assert!(
        (8.0..=10.0).contains(&width) && (5.6..=6.6).contains(&depth),
        "{name}: {width} x {depth}"
      );
      // Eaves a man can touch, or with a loft's knee wall a short ladder reaches; a
      // ridge two storeys up.
      assert!(
        (2.4..=3.6).contains(&plan.eaves()),
        "{name}: eaves at {}",
        plan.eaves()
      );
      if matches!(plan.roof.form, RoofForm::Gable { .. }) {
        assert!(
          (4.0..=9.0).contains(&plan.ridge_height()),
          "{name}: ridge at {}",
          plan.ridge_height()
        );
      }
    }

    checked += 1;
  }

  assert_eq!(DoorSize::HOUSE.leaf_width, 0.9);
  assert_eq!(DoorSize::HOUSE.leaf_height, 2.0);
  assert_eq!(checked, KINDS * 7 * 6, "plans measured");
}
