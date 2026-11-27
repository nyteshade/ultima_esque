//! A window's shutters, folded back against the wall: boards, ledges and strap hinges.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading, Surface};
use crate::number::{nearest, real};
use crate::shape::{Shape, cuboid};

use super::building_plan::BuildingPlan;
use super::lay::Grained;
use super::opening::{Fill, Opening, WallRef, WindowFill};

/// Thickness of a shutter, in metres: an inch board.
const SHUTTER_THICKNESS: f64 = 0.03;

/// The gap between an open shutter and the face of the wall it is folded back to, in
/// metres: it hangs on pintles driven into the jamb and stands clear of the roughest
/// stone.
const SHUTTER_GAP: f64 = 0.045;

/// How far from the opening's side an open shutter's hinged edge lies, in metres.
const SHUTTER_ASIDE: f64 = 0.04;

/// Width of one board of a shutter, in metres: a 5-inch board.
const SHUTTER_BOARD: f64 = 0.125;

/// The gap drawn between two boards of a shutter, in metres: a V-joint's shadow.
const BOARD_JOINT: f64 = 0.006;

/// Height and thickness of a shutter's ledge, in metres.
const LEDGE: (f64, f64) = (0.08, 0.02);

/// How far in from a shutter's top and bottom its ledges are, in metres.
const LEDGE_INSET: f64 = 0.15;

/// Height and thickness of a shutter's strap hinge, in metres.
const STRAP: (f64, f64) = (0.035, 0.005);

/// Colour of shutters. Same value as `shutters` in `renderer/interiors/yard/building.js`.
pub(super) const SHUTTER_GREEN: [u8; 3] = [0x4f, 0x6a, 0x4a];

impl BuildingPlan {
  /// A pair of shutters folded back flat against the outside of the wall, one each side
  /// of the window, in the frame of its opening: each of upright boards held by two
  /// ledges (which face out when it is open), on two strap hinges. From farther off,
  /// each is one board.
  pub(super) fn shutters(&self, opening: &Opening, detail: Detail) -> Mesh {
    let mut mesh = Mesh::new();
    let (half, height) = (opening.width / 2.0, opening.height);
    let (_, ahead) = self.opening_reach(opening);
    let (back, front) = (ahead + SHUTTER_GAP, ahead + SHUTTER_GAP + SHUTTER_THICKNESS);
    let paint = Paint::new(SHUTTER_GREEN, Surface::Wood);

    // A shutter is seen as far off as its width is, a patch of colour beside the window.
    if !detail.shows(SHUTTER_BOARD) {
      return mesh;
    }

    let (mut wood, mut iron) = (Grained::new(), Shape::new());
    let fine = detail.shows(BOARD_JOINT);
    let boards = if fine {
      nearest(half / SHUTTER_BOARD).max(1)
    } else {
      1
    };
    let joint = if fine { BOARD_JOINT / 2.0 } else { 0.0 };

    for side in [-1.0, 1.0] {
      // A leaf with no wall to fold back against (another opening, or its shutter, is
      // in the way) is not hung: the window is shut from the other side alone.
      if !self.shutter_has_room(opening, side) {
        continue;
      }

      let hinge = side * (half + SHUTTER_ASIDE);

      for board in 0..boards {
        let edge = |at: usize| hinge + side * half * real(at) / real(boards);
        let (near, far) = (edge(board), edge(board + 1));

        wood.put(
          &cuboid(
            Vec3::new(near.min(far) + joint, 0.0, back),
            Vec3::new(near.max(far) - joint, height, front),
          ),
          Vec3::Y,
        );
      }

      if !fine {
        continue;
      }

      let far = hinge + side * half;

      for level in [LEDGE_INSET, height - LEDGE_INSET - LEDGE.0] {
        wood.put(
          &cuboid(
            Vec3::new(hinge.min(far) + joint, level, front),
            Vec3::new(hinge.max(far) - joint, level + LEDGE.0, front + LEDGE.1),
          ),
          Vec3::X,
        );

        // The strap lies on the ledge and runs back to its pintle at the jamb.
        let strap = (side * half, hinge + side * half * STRAP_REACH);
        let foot = level + (LEDGE.0 - STRAP.0) / 2.0;

        iron.merge(&cuboid(
          Vec3::new(strap.0.min(strap.1), foot, front + LEDGE.1),
          Vec3::new(
            strap.0.max(strap.1),
            foot + STRAP.0,
            front + LEDGE.1 + STRAP.1,
          ),
        ));
      }
    }

    wood.paint(&mut mesh, &paint, Shading::Flat);
    mesh.add(&iron, &self.materials.iron, Shading::Flat);
    mesh
  }
}

impl BuildingPlan {
  /// The length of wall an open shutter leaf of `opening` takes up beside it, in metres.
  fn shutter_reach(opening: &Opening) -> f64 {
    match opening.fill {
      Fill::Window(WindowFill { shutters: true, .. }) => opening.width / 2.0 + SHUTTER_ASIDE,
      _ => 0.0,
    }
  }

  /// True when the leaf on one side of a window (`side` -1 or 1 along the wall) has bare
  /// wall to fold back against: no other opening of the same wall whose height overlaps
  /// the window's lies within the leaf's reach and that opening's own leaf's. A round
  /// tower's windows stand far apart and always have.
  fn shutter_has_room(&self, opening: &Opening, side: f64) -> bool {
    if !matches!(opening.wall, WallRef::Outer(_)) {
      return true;
    }

    let (low, high) = self.opening_rise(opening);
    let reach = Self::shutter_reach(opening);

    !self.openings.iter().any(|other| {
      let (other_low, other_high) = self.opening_rise(other);
      let apart = (other.along - opening.along) * side;
      let gap = apart - opening.width / 2.0 - other.width / 2.0;

      other.wall == opening.wall
        && apart > 0.0
        && other_low < high
        && other_high > low
        && gap < reach + Self::shutter_reach(other) + SHUTTER_ASIDE
    })
  }
}

/// How far across a shutter its strap hinge reaches, as a share of its width.
const STRAP_REACH: f64 = 0.6;
