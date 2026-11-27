//! A door built in its opening: frame, threshold, step and the leaves that swing.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::model::{Motion, MovingPart};
use crate::shape::cuboid;

use super::building_plan::{BuildingPlan, FLOOR_RISE};
use super::door::{
  DOOR_CLEARANCE, DOOR_FRAME, DOOR_STOP, DOOR_SWING, DOOR_THICKNESS, DOOR_THRESHOLD, DoorSize,
};
use super::opening::Opening;

/// How deep a door frame is, front to back, in metres: a 4-inch post.
pub(super) const FRAME_DEPTH: f64 = 0.1;

/// How far a frame is let into the wall beyond the opening's edge, in metres. A frame is
/// built in as the wall goes up; this also closes the sliver a flat frame leaves against
/// the curved reveal of a round tower.
const FRAME_BEDDING: f64 = 0.02;

/// How deep the stop is that a leaf shuts against, front to back, in metres: the part
/// of the frame outside the leaf, to the frame's outer face.
const STOP_DEPTH: f64 = FRAME_DEPTH / 2.0 - DOOR_THICKNESS / 2.0 - DOOR_CLEARANCE;

/// How far the stone step outside a door reaches from the wall, in metres: one tread.
const STEP_REACH: f64 = 0.4;

/// How much wider than the doorway the step is at each side, in metres.
const STEP_SHOULDER: f64 = 0.15;

/// How far the step is bedded below the ground, in metres, so no gap shows on a slope.
const STEP_BEDDING: f64 = 0.2;

/// One door, built in the frame of its opening (x along the wall, y up, z out).
pub(super) struct DoorParts {
  /// Frame, threshold and step: what does not move.
  pub(super) fixed: Mesh,
  /// The leaves, each with the hinge line it swings on.
  pub(super) leaves: Vec<MovingPart>,
}

impl BuildingPlan {
  /// A door in the frame of its opening: the frame lining the jambs and the head, the
  /// threshold across the foot, a stone step outside an outside door, and each leaf as a
  /// part that swings on its jamb. The horizon level has no openings and so no doors.
  pub(super) fn door_parts(&self, opening: &Opening, size: &DoorSize, detail: Detail) -> DoorParts {
    let made = &self.materials;
    let mut fixed = Mesh::new();
    let mut leaves = Vec::new();
    let (half, height) = (opening.width / 2.0, opening.height);
    let (behind, ahead) = self.opening_reach(opening);

    if detail.lod == Lod::Horizon {
      return DoorParts { fixed, leaves };
    }

    if detail.shows(DOOR_FRAME) {
      let depth = (-FRAME_DEPTH / 2.0, FRAME_DEPTH / 2.0);

      for side in [-1.0, 1.0] {
        let (inner, outer) = (side * (half - DOOR_FRAME), side * (half + FRAME_BEDDING));
        let jamb = cuboid(
          Vec3::new(inner.min(outer), 0.0, depth.0),
          Vec3::new(inner.max(outer), height + FRAME_BEDDING, depth.1),
        );

        fixed.add(&jamb, &made.timber.along(Vec3::Y), Shading::Flat);
      }

      let head = cuboid(
        Vec3::new(-half + DOOR_FRAME, height - DOOR_FRAME, depth.0),
        Vec3::new(half - DOOR_FRAME, height + FRAME_BEDDING, depth.1),
      );
      let threshold = cuboid(
        Vec3::new(-half + DOOR_FRAME, 0.0, -behind),
        Vec3::new(half - DOOR_FRAME, DOOR_THRESHOLD, ahead),
      );

      fixed.add(&head, &made.timber.along(Vec3::X), Shading::Flat);

      if detail.shows(DOOR_STOP) {
        // The rebate: a stop on the outside of the leaf, down both jambs and across the
        // head, that the leaf shuts against.
        let (near, far) = (depth.1 - STOP_DEPTH, depth.1);
        let inner = half - DOOR_FRAME - DOOR_STOP;

        for side in [-1.0, 1.0] {
          let (from, to) = (side * inner, side * (half - DOOR_FRAME));
          let stop = cuboid(
            Vec3::new(from.min(to), DOOR_THRESHOLD, near),
            Vec3::new(from.max(to), height - DOOR_FRAME, far),
          );

          fixed.add(&stop, &made.timber.along(Vec3::Y), Shading::Flat);
        }

        let stop = cuboid(
          Vec3::new(-inner, height - DOOR_FRAME - DOOR_STOP, near),
          Vec3::new(inner, height - DOOR_FRAME, far),
        );

        fixed.add(&stop, &made.timber.along(Vec3::X), Shading::Flat);
      }

      fixed.add(&threshold, &made.dressing, Shading::Flat);
    }

    if self.is_outside(opening) && opening.storey == 0 {
      let step = cuboid(
        Vec3::new(-half - STEP_SHOULDER, -FLOOR_RISE - STEP_BEDDING, ahead),
        Vec3::new(half + STEP_SHOULDER, 0.0, ahead + STEP_REACH),
      );

      fixed.add(&step, &made.dressing, Shading::Flat);
    }

    for leaf in size.leaf_boxes() {
      let mesh = self.leaf_mesh(&leaf, detail);

      if detail.lod == Lod::Far {
        fixed.append(&mesh);
      } else {
        leaves.push(MovingPart {
          mesh,
          sheets: Mesh::new(),
          pivot: Vec3::new(
            if leaf.hinge < 0.0 {
              leaf.left
            } else {
              leaf.right
            },
            0.0,
            0.0,
          ),
          // A leaf hinged on its left jamb turns inward about the upward axis; one
          // hinged on its right, about the downward one.
          axis: Vec3::Y * -leaf.hinge,
          motion: Motion::Door { swing: DOOR_SWING },
        });
      }
    }

    DoorParts { fixed, leaves }
  }
}
