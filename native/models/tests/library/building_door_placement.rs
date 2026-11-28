//! Where a door hangs in its wall: an outside door near the outside face, so the wall
//! shows outside as a shallow step and inside as a deep reveal, and no leaf, shut or
//! open, standing in the wall's solid.

use models::{DOOR_HINGE_BEHIND, Detail, Fill, Lod, Motion, Vec3};

use crate::building_fit::local;
use crate::building_plans::every_plan;

/// How far a door frame stands into and out of the wall from the wall's middle, in
/// metres: half of its 4-inch depth. Same value as `FRAME_DEPTH` in `door_mesh.rs`,
/// halved.
const FRAME_HALF_DEPTH: f64 = 0.05;

/// How far an outside door's frame may stand in from the outside face of its wall, in
/// metres: a hand's breadth and a half. A door in a thick wall is hung near the outside
/// face, so the wall shows outside as a shallow step and inside as a deep reveal.
const FRAME_FROM_OUTSIDE: f64 = 0.15;

#[test]
fn every_outside_door_hangs_near_the_outside_face_and_no_leaf_stands_in_the_wall() {
  let mut outside_doors = 0;
  let mut leaves = 0;

  for (name, plan) in every_plan() {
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

      if plan.is_outside(opening) {
        if plan.footprint.is_round() {
          // A round tower's door keeps its frame on the chord across the inside face,
          // where a flat frame meets both jambs of an opening whose sides splay: moved
          // out along the radius it would stand clear of those sides.
          assert!(
            behind.abs() < 1e-9,
            "{name}: a round tower's door frame stands {behind} m off the inside face"
          );
        } else {
          // The frame's outer face, less the wall's outside face.
          let gap = ahead - FRAME_HALF_DEPTH;

          assert!(
            (0.0..=FRAME_FROM_OUTSIDE).contains(&gap),
            "{name}: the door at {} stands {gap:.3} m in from the outside face",
            opening.along
          );
        }

        outside_doors += 1;
      }

      // No leaf, shut or open, reaches into the wall's solid: while it is within the
      // wall's thickness it stays inside the doorway's sides and under its head.
      for part in &joinery.moving {
        let pivot = local(&frame, part.pivot);

        if pivot.x.abs() > half
          || (pivot.z + DOOR_HINGE_BEHIND).abs() > 1e-6
          || pivot.y.abs() > 1e-6
        {
          continue;
        }

        let Motion::Door { swing } = part.motion else {
          continue;
        };

        for turn in [0.0, swing / 2.0, swing] {
          for vertex in &part.mesh.vertices {
            let [x, y, z] = vertex.position.map(f64::from);
            let opened = local(
              &frame,
              part.pivot + (Vec3::new(x, y, z) - part.pivot).turned_about(part.axis, turn),
            );
            let in_wall = opened.z > -behind && opened.z < ahead;

            assert!(
              !in_wall || (opened.x.abs() <= half + 1e-4 && opened.y <= opening.height + 1e-4),
              "{name}: a leaf of the door at {} turned {turn:.2} stands in the wall at \
               ({:.3}, {:.3})",
              opening.along,
              opened.x,
              opened.y
            );
          }
        }

        leaves += 1;
      }
    }
  }

  assert!(outside_doors > 100, "only {outside_doors} outside doors");
  assert!(leaves > 300, "only {leaves} leaves were turned");
}
