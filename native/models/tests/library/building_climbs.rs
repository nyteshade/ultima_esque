//! Upstairs can be reached: a walker climbs every stair of every building by walking,
//! every room of every storey can be walked to from where the stairs arrive, and the
//! hole each stair comes up through is guarded.

use std::collections::BTreeSet;

use models::{
  BuildingKind, BuildingPlan, ClimbKind, Collider, ColliderShape, Detail, Lod, Stairwell, Vec3,
  WALKER_HEIGHT, WALKER_KNEE, WALKER_RADIUS,
};

use crate::building_plans::{CLIMATES, SEEDS};
use crate::support::{real, whole};

/// How far apart the places are that a walker is tried at along a stair, in metres.
const PACE: f64 = 0.02;

/// Spacing of the places tried round a stair's hole, in metres.
const GUARD_STEP: f64 = 0.05;

/// How far round a stair's hole the floor is searched for a way to fall in, in metres.
const GUARD_REACH: f64 = 1.5;

/// True when a round body of `radius` with its middle at (`x`, `z`) reaches into an
/// outline.
fn touches(solid: &Collider, x: f64, z: f64, radius: f64) -> bool {
  let local = Vec3::new(x - solid.x, 0.0, z - solid.z).turned_y(-solid.turn);

  match solid.shape {
    ColliderShape::Round { radius: own } => local.length() < own + radius,
    ColliderShape::Rect {
      half_width,
      half_depth,
    } => {
      let (beyond_x, beyond_z) = (
        (local.x.abs() - half_width).max(0.0),
        (local.z.abs() - half_depth).max(0.0),
      );

      beyond_x.hypot(beyond_z) < radius
    }
  }
}

/// What stops a walker with its middle at (`x`, `z`) and its feet at `feet`, if anything
/// does: something it touches whose top is more than a knee above its feet and whose
/// base is below its head. The rule of `native/game/src/land/solid_outline.rs`.
fn stopper(solids: &[Collider], x: f64, z: f64, feet: f64) -> Option<&Collider> {
  solids.iter().find(|solid| {
    solid.base + solid.height > feet + WALKER_KNEE
      && solid.base < feet + WALKER_HEIGHT
      && touches(solid, x, z, WALKER_RADIUS)
  })
}

/// True when something stops a walker there.
fn stopped(solids: &[Collider], x: f64, z: f64, feet: f64) -> bool {
  stopper(solids, x, z, feet).is_some()
}

/// The height of what a walker stands on with its middle at (`x`, `z`) and its feet near
/// `feet`: the highest top under that point no more than a knee above its feet.
fn support(solids: &[Collider], x: f64, z: f64, feet: f64) -> Option<f64> {
  solids
    .iter()
    .filter(|solid| solid.blocks(x, z, 0.0))
    .map(|solid| solid.base + solid.height)
    .filter(|&top| top <= feet + WALKER_KNEE)
    .reduce(f64::max)
}

/// The plans the climbs are tried in: every kind, for three seeds in its usual style
/// and one in each climate's.
fn plans() -> Vec<(String, BuildingPlan)> {
  let mut plans = Vec::new();

  for kind in BuildingKind::ALL {
    for seed in [SEEDS[0], SEEDS[3], SEEDS[5]] {
      plans.push((
        format!("{} seed {seed}", kind.name()),
        BuildingPlan::of(kind, seed, &BuildingPlan::usual_style(kind)),
      ));
    }

    for climate in CLIMATES {
      plans.push((
        format!("{} in {}", kind.name(), climate.id()),
        BuildingPlan::of(
          kind,
          SEEDS[1],
          &models::BuildingStyle::of_climate(climate, SEEDS[1]),
        ),
      ));
    }
  }

  plans
}

#[test]
fn a_walker_climbs_every_stair_and_reaches_every_room_of_every_storey() {
  let (mut climbed, mut rooms, mut storeys) = (0, 0, 0);

  for (name, plan) in plans() {
    // Everything solid on every storey: the fabric's, and the furniture's.
    let mut solids = plan.solids();

    solids.extend(plan.contents(Detail::stock(Lod::Horizon)).colliders);

    let climbs = plan.climbs();

    for climb in &climbs {
      let (first, last) = (climb.line[0], climb.line[climb.line.len() - 1]);
      let upper = plan.floor_level(climb.from_storey + 1);
      let near = |points: Vec<(f64, f64)>, at: Vec3| {
        points
          .iter()
          .any(|&(x, z)| (x - at.x).hypot(z - at.z) < 0.1)
      };

      // The climb starts where the plan keeps a place clear at the stair's foot and
      // ends where it says a walker arrives on the floor above.
      assert!(
        near(plan.stair_feet(climb.from_storey), first),
        "{name}: a climb from storey {} starts off its stair's foot",
        climb.from_storey
      );
      assert!(
        near(plan.stair_heads(climb.from_storey + 1), last),
        "{name}: a climb from storey {} ends off its stair's head",
        climb.from_storey
      );

      let mut feet = first.y;

      for pair in climb.line.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let paces = whole(((to - from).length() / PACE).ceil()).max(1);

        for pace in 0..=paces {
          let at = from.lerp(to, real(pace) / real(paces));

          // A ladder is climbed along its line, hands and feet; a stair is walked, and
          // nothing may stop the walker on it.
          if climb.kind != ClimbKind::Ladder {
            assert!(
              !stopped(&solids, at.x, at.z, feet),
              "{name}: a walker is stopped at {:.2}, {:.2} with its feet at {feet:.2} on the \
               {:?} from storey {} by {:?}",
              at.x,
              at.z,
              climb.kind,
              climb.from_storey,
              stopper(&solids, at.x, at.z, feet)
            );
          }

          feet = support(&solids, at.x, at.z, feet).unwrap_or_else(|| {
            panic!(
              "{name}: nothing underfoot at {:.2}, {:.2} on the {:?} from storey {}",
              at.x, at.z, climb.kind, climb.from_storey
            )
          });
        }
      }

      assert!(
        (feet - upper).abs() < 1e-6,
        "{name}: the {:?} from storey {} brings a walker to {feet:.3}, where the floor above \
         is at {upper:.3}",
        climb.kind,
        climb.from_storey
      );
      assert!(
        (climb.rise * real(climb.steps) - (upper - plan.floor_level(climb.from_storey))).abs()
          < 1e-9,
        "{name}: a climb's steps do not add up to its storey"
      );
      climbed += 1;
    }

    // Every storey above the ground has a climb arriving at it, and every room of every
    // storey can be walked to from where a walker arrives on that storey.
    for storey in 0..plan.storeys.len() {
      assert!(
        storey == 0 || climbs.iter().any(|climb| climb.from_storey + 1 == storey),
        "{name}: nothing climbs to storey {storey}"
      );

      let room = plan.standing_room(storey);
      let &(x, z) = plan
        .arrivals(storey)
        .first()
        .unwrap_or_else(|| panic!("{name}: nobody arrives on storey {storey}"));
      let walk = room.walk_from(x, z);

      for part in plan.rooms.iter().filter(|part| part.storey == storey) {
        let (across, down) = (
          whole((part.east - part.west) / 0.25),
          whole((part.south - part.north) / 0.25),
        );
        let reached = (0..=across).any(|column| {
          (0..=down).any(|row| {
            walk.reaches(
              part.west + real(column) * 0.25,
              part.north + real(row) * 0.25,
            )
          })
        });

        assert!(
          reached,
          "{name}: a room of storey {storey} cannot be walked to from where its stair arrives"
        );
        rooms += 1;
      }

      storeys += 1;
    }
  }

  assert!(climbed >= 140, "only {climbed} stairs were climbed");
  assert!(rooms >= 300, "only {rooms} rooms were walked to");
  assert!(storeys >= 250, "only {storeys} storeys were looked at");
}

#[test]
fn the_hole_every_stair_comes_up_through_is_guarded() {
  let mut holes = 0;

  for (name, plan) in plans().into_iter().step_by(2) {
    let all = plan.solids();

    for climb in plan.climbs() {
      let level = plan.floor_level(climb.from_storey + 1);
      let head = climb.line[climb.line.len() - 1];
      // The ground round the hole: the box that holds it, grown.
      let (west, east, north, south) = match climb.well {
        Stairwell::Rect {
          west,
          east,
          north,
          south,
          ..
        } => (west, east, north, south),
        Stairwell::Sector { .. } => {
          let reach = plan.storey_radius(climb.from_storey + 1);

          (-reach, reach, -reach, reach)
        }
      };
      let (west, north) = (
        west.min(head.x) - GUARD_REACH,
        north.min(head.z) - GUARD_REACH,
      );
      let (east, south) = (
        east.max(head.x) + GUARD_REACH,
        south.max(head.z) + GUARD_REACH,
      );
      let solids: Vec<Collider> = all
        .iter()
        .copied()
        .filter(|solid| {
          let (half_x, half_z) = solid.half_extent();

          solid.x + half_x > west - 1.0
            && solid.x - half_x < east + 1.0
            && solid.z + half_z > north - 1.0
            && solid.z - half_z < south + 1.0
        })
        .collect();
      let columns = whole((east - west) / GUARD_STEP);
      let rows = whole((south - north) / GUARD_STEP);
      let place = |column: usize, row: usize| {
        (
          west + real(column) * GUARD_STEP,
          north + real(row) * GUARD_STEP,
        )
      };
      let start = (
        whole((head.x - west) / GUARD_STEP + 0.5),
        whole((head.z - north) / GUARD_STEP + 0.5),
      );
      // Walk everywhere a walker can get to from the stair's head without going below
      // the floor it arrived on by more than a tread or two; no step it can take may
      // drop it more than a knee.
      let mut seen = BTreeSet::new();
      let mut queue = vec![(start.0, start.1, level)];

      seen.insert((start.0, start.1));

      while let Some((column, row, feet)) = queue.pop() {
        let moves = [
          (column.wrapping_sub(1), row),
          (column + 1, row),
          (column, row.wrapping_sub(1)),
          (column, row + 1),
        ];

        for (next_column, next_row) in moves {
          if next_column > columns || next_row > rows || seen.contains(&(next_column, next_row)) {
            continue;
          }

          let (x, z) = place(next_column, next_row);

          if stopped(&solids, x, z, feet) {
            continue;
          }

          let under = support(&solids, x, z, feet);

          assert!(
            under.is_some_and(|under| under >= feet - WALKER_KNEE),
            "{name}: a walker at {x:.2}, {z:.2} on storey {} with its feet at {feet:.2} steps \
             off onto {under:?}",
            climb.from_storey + 1
          );

          let under = under.unwrap_or(feet);

          seen.insert((next_column, next_row));

          // Stay on the floor the stair arrives at: the stair itself was climbed above.
          if under >= level - WALKER_KNEE {
            queue.push((next_column, next_row, under));
          }
        }
      }

      assert!(
        seen.len() > 100,
        "{name}: only {} places round a stair's hole were tried",
        seen.len()
      );
      holes += 1;
    }
  }

  assert!(holes >= 70, "only {holes} holes were walked round");
}
