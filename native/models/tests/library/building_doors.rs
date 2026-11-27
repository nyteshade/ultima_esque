//! The promises a building's doors make: every leaf fits its doorway, every leaf opens
//! inward, and a walker passes every door while nothing wider than the way through does.

use models::{
  Collider, ColliderShape, DOOR_CLEARANCE, DOOR_FRAME, DOOR_HINGE_BEHIND, DOOR_STOP,
  DOOR_THRESHOLD, DOOR_UNDERCUT, Detail, Fill, Lod, Motion, Vec3, WALKER_RADIUS,
};

use crate::building_fit::local;
use crate::building_plans::every_plan;
use crate::support::{real, whole};

#[test]
fn every_door_leaf_lies_within_its_doorway_with_the_stated_clearance() {
  let mut leaves = 0;

  for (name, plan) in every_plan() {
    let fabric = plan.joinery(Detail::stock(Lod::Near));
    let mut hung = 0;

    for opening in &plan.openings {
      let Fill::Door(size) = &opening.fill else {
        continue;
      };
      let frame = plan
        .opening_frame(opening)
        .expect("a frame for every opening");
      let (behind, ahead) = plan.opening_reach(opening);
      // The clear space inside the frame: the doorway less the frame at each jamb and
      // the head and the threshold at the foot.
      let side = opening.width / 2.0 - DOOR_FRAME - DOOR_CLEARANCE;
      let (foot, head) = (
        DOOR_THRESHOLD + DOOR_UNDERCUT,
        opening.height - DOOR_FRAME - DOOR_CLEARANCE,
      );

      // By the plan: each leaf's box.
      for leaf in size.leaf_boxes() {
        assert!(
          leaf.left >= -side - 1e-9 && leaf.right <= side + 1e-9,
          "{name}: a leaf is too wide"
        );
        assert!(
          leaf.bottom >= foot - 1e-9 && leaf.top <= head + 1e-9,
          "{name}: a leaf is too tall"
        );
        assert!(
          (leaf.right - leaf.left - size.leaf_width).abs() < 1e-9,
          "{name}: leaf width"
        );
        assert!(
          (leaf.top - leaf.bottom - size.leaf_height).abs() < 1e-9,
          "{name}: leaf height"
        );
      }

      // By the mesh: every corner of every leaf hung in this doorway. A leaf belongs to
      // the doorway its hinge line stands in.
      for part in &fabric.moving {
        let pivot = local(&frame, part.pivot);

        if pivot.x.abs() > opening.width / 2.0
          || (pivot.z + DOOR_HINGE_BEHIND).abs() > 1e-6
          || pivot.y.abs() > 1e-6
        {
          continue;
        }

        for vertex in &part.mesh.vertices {
          let [x, y, z] = vertex.position.map(f64::from);
          let point = local(&frame, Vec3::new(x, y, z));

          // The boards keep the stated clearance; the ring handle and the strap hinges
          // stand a little proud of the leaf's faces, inside the wall's thickness.
          assert!(
            point.x.abs() <= side + 1e-4,
            "{name}: a leaf reaches {} past its jamb",
            point.x.abs() - side
          );
          assert!(
            point.y >= foot - 1e-4 && point.y <= head + 1e-4,
            "{name}: a leaf at height {}",
            point.y
          );
          assert!(
            point.z > -behind.max(0.1) && point.z < ahead,
            "{name}: a leaf stands out of its wall"
          );
        }

        hung += 1;
      }
    }

    let wanted: usize = plan
      .openings
      .iter()
      .map(|opening| match &opening.fill {
        Fill::Door(size) => usize::from(size.leaves),
        _ => 0,
      })
      .sum();

    assert_eq!(hung, wanted, "{name}: leaves hung in doorways");
    let doors = fabric
      .moving
      .iter()
      .filter(|part| matches!(part.motion, Motion::Door { .. }))
      .count();

    assert_eq!(
      doors, wanted,
      "{name}: every door leaf is a part that swings"
    );
    leaves += hung;
  }

  assert!(leaves > 1_000, "only {leaves} door leaves were measured");
}

/// How finely the way through a doorway is stepped, in metres.
const DOOR_STEP: f64 = 0.02;

/// How much wider than the way through a doorway the body is that must not pass, in
/// metres: a centimetre.
const TOO_WIDE: f64 = 0.01;

/// True when a round body of `radius` metres with its middle at (`x`, `z`) reaches into
/// an outline: nearer to it than its own radius. ([`Collider::blocks`] grows a rectangle
/// square-cornered, which is right for a wall met square on and too much for the turned
/// pieces of a round tower's wall beside a doorway.)
fn touches(wall: &Collider, x: f64, z: f64, radius: f64) -> bool {
  let local = Vec3::new(x - wall.x, 0.0, z - wall.z).turned_y(-wall.turn);

  match wall.shape {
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

#[test]
fn a_walker_passes_every_door_and_nothing_wider_than_the_way_between_its_stops_does() {
  let mut doors = 0;

  for (name, plan) in every_plan() {
    for storey in 0..plan.storeys.len() {
      let walls = plan.wall_colliders(storey);

      for opening in plan.openings.iter().filter(|o| o.storey == storey) {
        let Fill::Door(size) = &opening.fill else {
          continue;
        };
        let frame = plan
          .opening_frame(opening)
          .expect("a frame for every opening");
        let (behind, ahead) = plan.opening_reach(opening);
        let way = size.passage_width();
        // Along the middle of the doorway, from a pace outside the wall to a pace
        // inside: is a body of this radius ever stopped?
        let stopped = |radius: f64| {
          let steps = whole((behind + ahead + 2.0) / DOOR_STEP);

          (0..=steps).any(|step| {
            let at = frame.point(Vec3::Z * (-behind - 1.0 + real(step) * DOOR_STEP));

            walls.iter().any(|wall| touches(wall, at.x, at.z, radius))
          })
        };

        assert!(
          way > WALKER_RADIUS * 2.0,
          "{name}: a doorway {way} m wide between its stops"
        );
        assert!(
          (way - (size.clear_width() - DOOR_STOP * 2.0 + DOOR_CLEARANCE * 2.0)).abs() < 1e-9,
          "{name}: the way through is the leaves less the stops"
        );
        assert!(
          !stopped(WALKER_RADIUS),
          "{name}: a walker is stopped in the doorway at {} on storey {storey}",
          opening.along
        );
        assert!(
          stopped(way / 2.0 + TOO_WIDE / 2.0),
          "{name}: the doorway at {} on storey {storey} passes a body wider than the \
           way between its stops",
          opening.along
        );
        doors += 1;
      }
    }
  }

  assert!(doors > 1_000, "only {doors} doors were walked through");
}

#[test]
fn every_door_leaf_opens_into_the_building_and_both_leaves_of_a_pair_the_same_way() {
  let mut leaves = 0;

  for (name, plan) in every_plan().into_iter().step_by(5) {
    let joinery = plan.joinery(Detail::stock(Lod::Near));

    for opening in &plan.openings {
      let Fill::Door(_) = &opening.fill else {
        continue;
      };
      let frame = plan
        .opening_frame(opening)
        .expect("a frame for every opening");

      for part in &joinery.moving {
        let Motion::Door { swing } = part.motion else {
          continue;
        };
        let pivot = local(&frame, part.pivot);

        if pivot.x.abs() > opening.width / 2.0
          || (pivot.z + DOOR_HINGE_BEHIND).abs() > 1e-6
          || pivot.y.abs() > 1e-6
        {
          continue;
        }

        // Turn the leaf's far edge by its swing about its own axis: it must end up on
        // the inside of the wall (behind the opening's frame), whichever jamb it hangs on.
        let far = part
          .mesh
          .vertices
          .iter()
          .map(|vertex| {
            let [x, y, z] = vertex.position.map(f64::from);

            Vec3::new(x, y, z)
          })
          .max_by(|a, b| {
            (*a - part.pivot)
              .length()
              .total_cmp(&(*b - part.pivot).length())
          })
          .expect("a leaf has corners");
        let opened = part.pivot + (far - part.pivot).turned_about(part.axis, swing.min(1.5));

        assert!(
          local(&frame, opened).z < -0.3,
          "{name}: a leaf of the door at {} opens outward",
          opening.along
        );
        leaves += 1;
      }
    }
  }

  assert!(leaves > 200, "only {leaves} leaves were opened");
}

/// How far a door frame stands into and out of the wall from the wall's middle, in
/// metres: half of its 4-inch depth. Same value as `FRAME_DEPTH` in `door_mesh.rs`,
/// halved.
const FRAME_HALF_DEPTH: f64 = 0.05;

#[test]
fn an_open_leaf_stays_clear_of_its_frame_and_of_the_sides_of_its_doorway() {
  let mut leaves = 0;

  for (name, plan) in every_plan().into_iter().step_by(3) {
    let joinery = plan.joinery(Detail::stock(Lod::Near));

    for opening in &plan.openings {
      let Fill::Door(_) = &opening.fill else {
        continue;
      };
      let frame = plan
        .opening_frame(opening)
        .expect("a frame for every opening");
      let (behind, ahead) = plan.opening_reach(opening);
      let half = opening.width / 2.0;

      for part in &joinery.moving {
        let Motion::Door { swing } = part.motion else {
          continue;
        };
        let pivot = local(&frame, part.pivot);

        if pivot.x.abs() > half
          || (pivot.z + DOOR_HINGE_BEHIND).abs() > 1e-6
          || pivot.y.abs() > 1e-6
        {
          continue;
        }

        // Halfway open and wide open, every corner of the leaf keeps out of the frame's
        // jambs and, while it is within the wall's thickness, inside the doorway's sides.
        for turn in [swing / 2.0, swing] {
          for vertex in &part.mesh.vertices {
            let [x, y, z] = vertex.position.map(f64::from);
            let opened = local(
              &frame,
              part.pivot + (Vec3::new(x, y, z) - part.pivot).turned_about(part.axis, turn),
            );
            let in_wall = opened.z > -behind && opened.z < ahead;

            assert!(
              !in_wall || opened.x.abs() <= half + 1e-4,
              "{name}: a leaf of the door at {} opened {turn:.2} reaches {:.3} into the side \
               of its doorway",
              opening.along,
              opened.x.abs() - half
            );
            assert!(
              opened.z.abs() >= FRAME_HALF_DEPTH - 1e-4
                || opened.x.abs() <= half - DOOR_FRAME + 1e-4,
              "{name}: a leaf of the door at {} opened {turn:.2} cuts {:.3} into its frame",
              opening.along,
              opened.x.abs() - (half - DOOR_FRAME)
            );
          }
        }

        leaves += 1;
      }
    }
  }

  assert!(leaves > 300, "only {leaves} leaves were opened");
}
