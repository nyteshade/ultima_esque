//! One leaf of a plank door: boards, ledges and braces, strap hinges on pintles, studs,
//! a ring handle and a latch.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::number::{nearest, real};
use crate::shape::{Shape, bevel_block, block, cuboid, cylinder, frustum, torus};

use super::building_plan::BuildingPlan;
use super::door::{DOOR_THICKNESS, LeafBox};
use super::lay::{Grained, prism_by};

/// Width of one board of a plank door, in metres: a six-inch board.
const BOARD_WIDTH: f64 = 0.15;

/// How far the edges of each board are planed off, in metres: the V-joint between boards.
const BOARD_ARRIS: f64 = 0.006;

/// Height of a ledge (the cross batten that holds the boards), in metres.
const LEDGE_HEIGHT: f64 = 0.12;

/// Thickness of a ledge or a brace, in metres: an inch board on the inside of the door.
const LEDGE_THICKNESS: f64 = 0.025;

/// How far in from the top and bottom of the leaf the outer ledges are, in metres.
const LEDGE_INSET: f64 = 0.2;

/// How far a ledge stops short of each edge of the leaf, in metres, to clear the
/// frame's rebate when the door shuts.
const LEDGE_SHY: f64 = 0.03;

/// Height of a strap hinge's strap at the hinge and at its tip, in metres: it tapers
/// from 2½ inches to 1¼.
const STRAP_HEIGHTS: (f64, f64) = (0.065, 0.03);

/// Thickness of a strap hinge, in metres: 5 mm of wrought iron.
const STRAP_THICKNESS: f64 = 0.005;

/// How far across the leaf a strap hinge reaches, as a share of the leaf's width.
const STRAP_REACH: f64 = 0.7;

/// Radius and height of a pintle, the pin on the jamb a strap hinge turns on, in
/// metres.
const PINTLE: (f64, f64) = (0.011, 0.07);

/// Half the width and the height of a stud, the head of a clenched nail, in metres.
const STUD: (f64, f64) = (0.011, 0.007);

/// Height of the door's ring handle above its foot, in metres: a hand hanging at the
/// side of someone 1.75 m tall is at about 1.0 m.
const HANDLE_HEIGHT: f64 = 1.0;

/// Radius of a ring handle, in metres.
const HANDLE_RADIUS: f64 = 0.05;

/// Thickness of a ring handle's iron, in metres.
const HANDLE_IRON: f64 = 0.008;

/// How far in from the leaf's free edge the handle is, in metres.
const HANDLE_INSET: f64 = 0.09;

/// Half the size of the plate a ring handle hangs from, in metres.
const ROSE: f64 = 0.035;

/// Length and height of the latch bar on the back of the door, in metres.
const LATCH: (f64, f64) = (0.24, 0.03);

/// Sides of a ring handle round the ring and round its iron, up close.
const HANDLE_SIDES: (usize, usize) = (12, 6);

/// Sides of a pintle up close.
const PINTLE_SIDES: usize = 8;

/// The least height of a leaf that is banded with iron and has a third hinge, in
/// metres: the doors of halls and gates, taller than a house's 2 m.
const BANDED_FROM: f64 = 2.2;

/// The least width of a leaf that has a wicket (a small door within it) marked out, in
/// metres: a gate's leaf.
const WICKET_FROM: f64 = 1.4;

/// Width and height of a wicket, in metres: a man stoops through.
const WICKET: (f64, f64) = (0.7, 1.7);

/// Width of the bead that frames a wicket, in metres.
const WICKET_BEAD: f64 = 0.04;

/// How much darker the ledges on the back of a door are than its face: they never see
/// the weather that bleaches the front.
const LEDGE_TONE: f64 = 0.8;

impl BuildingPlan {
  /// One leaf of a door as a closed mesh in its opening's frame, its outside to +z:
  /// boards with V-joints, three ledges and two braces on the back, strap hinges on
  /// pintles with the studs of their nails, a ring handle on a plate and a latch; a
  /// tall leaf is banded with a third strap, a gate's has a wicket. From far off, a
  /// single slab.
  pub(super) fn leaf_mesh(&self, leaf: &LeafBox, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let (width, height) = (leaf.right - leaf.left, leaf.top - leaf.bottom);
    let middle = (leaf.left + leaf.right) / 2.0;

    if !detail.shows(BOARD_WIDTH) {
      mesh.add(
        &block(width, height, DOOR_THICKNESS).moved(Vec3::new(middle, leaf.bottom, 0.0)),
        &made.door.along(Vec3::Y),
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
        &made.door.along(Vec3::Y),
        Shading::Flat,
      );
    }

    if !detail.shows(LEDGE_THICKNESS) {
      return mesh;
    }

    let (back, front) = (-DOOR_THICKNESS / 2.0, DOOR_THICKNESS / 2.0);
    let (hinge_edge, free_edge) = if leaf.hinge < 0.0 {
      (leaf.left, leaf.right)
    } else {
      (leaf.right, leaf.left)
    };
    let mut levels = vec![
      leaf.bottom + LEDGE_INSET,
      leaf.top - LEDGE_INSET - LEDGE_HEIGHT,
    ];

    levels.insert(1, (levels[0] + levels[1]) / 2.0);

    let mut wood = Grained::new();
    let mut iron = Shape::new();

    for (at, &level) in levels.iter().enumerate() {
      wood.put(
        &cuboid(
          Vec3::new(leaf.left + LEDGE_SHY, level, back - LEDGE_THICKNESS),
          Vec3::new(leaf.right - LEDGE_SHY, level + LEDGE_HEIGHT, back),
        ),
        Vec3::X,
      );

      // A brace rises from the hinge side of each ledge to the free side of the next,
      // carrying the door's weight back to its hinges.
      if let Some(&above) = levels.get(at + 1) {
        let (low, high) = (level + LEDGE_HEIGHT, above);
        let (near, far) = (
          hinge_edge - leaf.hinge * LEDGE_SHY,
          free_edge + leaf.hinge * LEDGE_SHY,
        );
        let lean = -leaf.hinge * LEDGE_HEIGHT;
        let outline = [
          (near, low),
          (near + lean, low),
          (far, high),
          (far - lean, high),
        ];

        wood.put(
          &prism_by(&outline, (back - LEDGE_THICKNESS, back), Vec3::new),
          Vec3::new(far - near, high - low, 0.0),
        );
      }

      // A strap on the outside over the top and bottom ledges, and the middle one too
      // on a tall door.
      if at != 1 || height >= BANDED_FROM {
        let middle_y = level + LEDGE_HEIGHT / 2.0;
        let tip = hinge_edge - leaf.hinge * width * STRAP_REACH;
        let outline = [
          (hinge_edge, middle_y - STRAP_HEIGHTS.0 / 2.0),
          (tip, middle_y - STRAP_HEIGHTS.1 / 2.0),
          (tip, middle_y + STRAP_HEIGHTS.1 / 2.0),
          (hinge_edge, middle_y + STRAP_HEIGHTS.0 / 2.0),
        ];

        iron.merge(&prism_by(
          &outline,
          (front, front + STRAP_THICKNESS),
          Vec3::new,
        ));
        iron.merge(
          &cylinder(PINTLE.0, PINTLE.1, detail.sides(PINTLE_SIDES)).moved(Vec3::new(
            hinge_edge - leaf.hinge * PINTLE.0,
            middle_y - PINTLE.1 / 2.0,
            front + PINTLE.0,
          )),
        );
      }

      // Two nails through every board into each ledge, their heads showing outside.
      for nail in 0..boards * 2 {
        let x = leaf.left + board * (real(nail) + 0.5) / 2.0;
        let stud = frustum(STUD.0, 0.0, STUD.1, 4)
          .bent(|point| Vec3::new(point.x, point.z, point.y))
          .inside_out();

        iron.merge(&stud.moved(Vec3::new(
          x,
          level + LEDGE_HEIGHT * if nail % 2 == 0 { 0.25 } else { 0.75 },
          front + STRAP_THICKNESS,
        )));
      }
    }

    // The ring hangs flat against the outside of the leaf, near its free edge, from a
    // plate; its latch bar lies across the back.
    let handle = Vec3::new(
      free_edge + leaf.hinge * HANDLE_INSET,
      leaf.bottom + HANDLE_HEIGHT,
      front,
    );
    let ring = torus(
      HANDLE_RADIUS,
      HANDLE_IRON,
      detail.sides(HANDLE_SIDES.0),
      detail.sides(HANDLE_SIDES.1),
    )
    .bent(|point| Vec3::new(point.x, point.z, point.y))
    .inside_out();
    let latch_far = free_edge + leaf.hinge * LATCH.0;

    iron.merge(&cuboid(
      handle + Vec3::new(-ROSE, HANDLE_RADIUS - ROSE, 0.0),
      handle + Vec3::new(ROSE, HANDLE_RADIUS + ROSE, STRAP_THICKNESS),
    ));
    iron.merge(&cuboid(
      Vec3::new(
        free_edge.min(latch_far) + LEDGE_SHY,
        handle.y,
        back - STRAP_THICKNESS * 2.0,
      ),
      Vec3::new(
        free_edge.max(latch_far) - LEDGE_SHY,
        handle.y + LATCH.1,
        back,
      ),
    ));

    if width >= WICKET_FROM {
      // A wicket marked out in the leaf by a bead all round it.
      let (left, right) = (middle - WICKET.0 / 2.0, middle + WICKET.0 / 2.0);
      let (low, high) = (leaf.bottom + LEDGE_INSET / 2.0, leaf.bottom + WICKET.1);

      for (from, to) in [
        ((left, low), (left + WICKET_BEAD, high)),
        ((right - WICKET_BEAD, low), (right, high)),
        ((left, high - WICKET_BEAD), (right, high)),
      ] {
        wood.put(
          &cuboid(
            Vec3::new(from.0, from.1, front),
            Vec3::new(to.0, to.1, front + STRAP_THICKNESS * 2.0),
          ),
          Vec3::new(to.0 - from.0, to.1 - from.1, 0.0),
        );
      }
    }

    wood.paint(&mut mesh, &made.door.toned(LEDGE_TONE), Shading::Flat);
    mesh.add(&iron, &made.iron, Shading::Flat);
    mesh.add(
      &ring.moved(handle + Vec3::Z * HANDLE_IRON),
      &made.iron,
      Shading::Soft,
    );
    mesh
  }
}
