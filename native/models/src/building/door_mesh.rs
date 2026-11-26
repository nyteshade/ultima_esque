//! A door built in its opening: frame, threshold, step and the leaves that swing.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::model::{Motion, MovingPart};
use crate::number::{nearest, real};
use crate::shape::{bevel_block, block, cuboid, torus};

use super::building_plan::{BuildingPlan, FLOOR_RISE};
use super::door::{DOOR_FRAME, DOOR_SWING, DOOR_THICKNESS, DOOR_THRESHOLD, DoorSize, LeafBox};
use super::opening::Opening;

/// How deep a door frame is, front to back, in metres: a 4-inch post.
const FRAME_DEPTH: f64 = 0.1;

/// How far a frame is let into the wall beyond the opening's edge, in metres. A frame is
/// built in as the wall goes up; this also closes the sliver a flat frame leaves against
/// the curved reveal of a round tower.
const FRAME_BEDDING: f64 = 0.02;

/// Width of one board of a plank door, in metres: a six-inch board.
const BOARD_WIDTH: f64 = 0.15;

/// How far the edges of each board are planed off, in metres: the V-joint between boards.
const BOARD_ARRIS: f64 = 0.006;

/// Height of a ledge (the cross batten that holds the boards), in metres.
const LEDGE_HEIGHT: f64 = 0.12;

/// Thickness of a ledge, in metres: an inch board on the inside of the door.
const LEDGE_THICKNESS: f64 = 0.025;

/// How far in from the top and bottom of the leaf the ledges are, in metres.
const LEDGE_INSET: f64 = 0.2;

/// Height of a strap hinge's strap, in metres.
const STRAP_HEIGHT: f64 = 0.05;

/// Thickness of a strap hinge, in metres: 5 mm of wrought iron.
const STRAP_THICKNESS: f64 = 0.005;

/// How far across the leaf a strap hinge reaches, as a share of the leaf's width.
const STRAP_REACH: f64 = 0.7;

/// Height of the door's ring handle above its foot, in metres: a hand hanging at the
/// side of someone 1.75 m tall is at about 1.0 m.
const HANDLE_HEIGHT: f64 = 1.0;

/// Radius of a ring handle, in metres.
const HANDLE_RADIUS: f64 = 0.05;

/// Thickness of a ring handle's iron, in metres.
const HANDLE_IRON: f64 = 0.008;

/// How far in from the leaf's free edge the handle is, in metres.
const HANDLE_INSET: f64 = 0.09;

/// How far the stone step outside a door reaches from the wall, in metres: one tread.
const STEP_REACH: f64 = 0.4;

/// How much wider than the doorway the step is at each side, in metres.
const STEP_SHOULDER: f64 = 0.15;

/// How far the step is bedded below the ground, in metres, so no gap shows on a slope.
const STEP_BEDDING: f64 = 0.2;

/// Sides of a ring handle round the ring and round its iron, up close.
const HANDLE_SIDES: (usize, usize) = (12, 6);

/// One door, built in the frame of its opening (x along the wall, y up, z out).
pub(super) struct DoorParts {
  /// Frame, threshold and step: what does not move.
  pub(super) fixed: Mesh,
  /// The leaves, each with the hinge line it swings on.
  pub(super) leaves: Vec<MovingPart>,
}

impl BuildingPlan {
  /// One leaf of a door as a closed mesh in its opening's frame: boards, ledges, strap
  /// hinges and a ring handle up close; a single slab from far off.
  fn leaf_mesh(&self, leaf: &LeafBox, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let (width, height) = (leaf.right - leaf.left, leaf.top - leaf.bottom);
    let middle = (leaf.left + leaf.right) / 2.0;
    let foot = Vec3::new(middle, leaf.bottom, 0.0);

    if !detail.shows(BOARD_WIDTH) {
      mesh.add(
        &block(width, height, DOOR_THICKNESS).moved(foot),
        &made.door,
        Shading::Flat,
      );

      return mesh;
    }

    let boards = nearest(width / BOARD_WIDTH).max(1);
    let board = width / real(boards);

    for at in 0..boards {
      let x = leaf.left + board * (real(at) + 0.5);
      let plank = bevel_block(board, height, DOOR_THICKNESS, BOARD_ARRIS);

      mesh.add(
        &plank.moved(Vec3::new(x, leaf.bottom, 0.0)),
        &made.door,
        Shading::Flat,
      );
    }

    if detail.shows(LEDGE_THICKNESS) {
      let behind = -(DOOR_THICKNESS + LEDGE_THICKNESS) / 2.0;
      let ahead = (DOOR_THICKNESS + STRAP_THICKNESS) / 2.0;
      let hinge_edge = if leaf.hinge < 0.0 {
        leaf.left
      } else {
        leaf.right
      };
      let free_edge = if leaf.hinge < 0.0 {
        leaf.right
      } else {
        leaf.left
      };

      for level in [
        leaf.bottom + LEDGE_INSET,
        leaf.top - LEDGE_INSET - LEDGE_HEIGHT,
      ] {
        let ledge = block(width - BOARD_ARRIS * 2.0, LEDGE_HEIGHT, LEDGE_THICKNESS);
        let strap = block(width * STRAP_REACH, STRAP_HEIGHT, STRAP_THICKNESS);
        let strap_middle = hinge_edge - leaf.hinge * width * STRAP_REACH / 2.0;
        let strap_foot = level + (LEDGE_HEIGHT - STRAP_HEIGHT) / 2.0;

        mesh.add(
          &ledge.moved(Vec3::new(middle, level, behind)),
          &made.door.toned(LEDGE_TONE),
          Shading::Flat,
        );
        mesh.add(
          &strap.moved(Vec3::new(strap_middle, strap_foot, ahead)),
          &made.iron,
          Shading::Flat,
        );
      }

      // The ring hangs flat against the outside of the leaf, near its free edge.
      let ring = torus(
        HANDLE_RADIUS,
        HANDLE_IRON,
        detail.sides(HANDLE_SIDES.0),
        detail.sides(HANDLE_SIDES.1),
      )
      .bent(|point| Vec3::new(point.x, point.z, point.y));
      let at = Vec3::new(
        free_edge + leaf.hinge * HANDLE_INSET,
        leaf.bottom + HANDLE_HEIGHT,
        DOOR_THICKNESS / 2.0 + HANDLE_IRON,
      );

      mesh.add(&ring.inside_out().moved(at), &made.iron, Shading::Soft);
    }

    mesh
  }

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

        fixed.add(&jamb, &made.timber, Shading::Flat);
      }

      let head = cuboid(
        Vec3::new(-half + DOOR_FRAME, height - DOOR_FRAME, depth.0),
        Vec3::new(half - DOOR_FRAME, height + FRAME_BEDDING, depth.1),
      );
      let threshold = cuboid(
        Vec3::new(-half + DOOR_FRAME, 0.0, -behind),
        Vec3::new(half - DOOR_FRAME, DOOR_THRESHOLD, ahead),
      );

      fixed.add(&head, &made.timber, Shading::Flat);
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
          axis: Vec3::Y,
          motion: Motion::Door { swing: DOOR_SWING },
        });
      }
    }

    DoorParts { fixed, leaves }
  }
}

/// How much darker the ledges on the back of a door are than its face: they never see
/// the weather that bleaches the front.
const LEDGE_TONE: f64 = 0.8;
