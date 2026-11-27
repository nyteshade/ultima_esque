//! A bench built round a tree: a six-sided seat of boards on legs, with the trunk
//! through its middle.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::prism;

use crate::landmark::kit::Kit;
use crate::landmark::palette::{DARK_TIMBER, TIMBER};

/// How many sides the bench has.
const SIDES: usize = 6;

/// Radius of the hole left for the trunk and of the seat's outer edge, over the
/// corners, in metres: room for a tree 2 ft 6 in through, and a seat 17 in deep.
const RING: (f64, f64) = (0.6, 1.1);

/// Height of the seat, in metres: 17 in, the length of a shin.
const SEAT: f64 = 0.44;

/// Thickness of the seat's boards, in metres.
const BOARD: f64 = 0.04;

/// How many boards deep each side of the seat is.
const BOARDS: usize = 3;

/// Gap between two boards, in metres.
const GAP: f64 = 0.012;

/// Side of a leg, in metres.
const LEG: f64 = 0.07;

/// Builds the bench round the origin, where the tree stands.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let seat = Paint::new(TIMBER, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let step = TAU / real(SIDES);
  let boards = if kit.is_close() { BOARDS } else { 1 };
  let depth = (RING.1 - RING.0) / real(boards);

  kit.collide(Collider::round(0.0, 0.0, RING.1 * (step / 2.0).cos(), SEAT));

  if kit.is_horizon() {
    // The seat as one six-sided ring.
    let ring = [
      (RING.1, SEAT - BOARD),
      (RING.1, SEAT),
      (RING.0, SEAT),
      (RING.0, SEAT - BOARD),
      (RING.1, SEAT - BOARD),
    ];

    kit.add_round(&crate::shape::lathe(&ring, SIDES), &seat, Shading::Flat);

    return kit.finish();
  }

  for side in 0..SIDES {
    let turn = Frame::IDENTITY.turned_y(step * real(side));

    for board in 0..boards {
      // Each board is a trapezium: one side of a six-sided ring, seen from above.
      let (inner, outer) = (
        RING.0 + depth * real(board) + GAP / 2.0,
        RING.0 + depth * real(board + 1) - GAP / 2.0,
      );
      let half = |radius: f64| radius * (step / 2.0).tan() - GAP / 2.0;
      let (near, far) = (inner * (step / 2.0).cos(), outer * (step / 2.0).cos());
      // Carried up through the board's thickness: the outline is in x and z.
      let outline = [
        (-half(inner), -near),
        (half(inner), -near),
        (half(outer), -far),
        (-half(outer), -far),
      ];
      let shape = prism(&outline, Vec3::Y * (SEAT - BOARD), Vec3::Y * SEAT, Vec3::Z);

      kit.place(
        shape,
        &turn,
        &seat.toned(1.0 - 0.05 * real(board)),
        Shading::Flat,
      );
    }

    // A leg under each corner, inside and out, and a bearer between them.
    let corner = Frame::IDENTITY.turned_y(step * (real(side) + 0.5));

    for radius in [RING.0 + LEG, RING.1 - LEG * 1.5] {
      kit.timber(
        [LEG, SEAT - BOARD, LEG],
        &Frame::at(Vec3::Z * -radius).then(&corner),
        &dark,
      );
    }

    kit.timber(
      [LEG * 0.8, LEG, RING.1 - RING.0 - LEG],
      &Frame::at(Vec3::new(0.0, SEAT - BOARD - LEG, -(RING.0 + RING.1) / 2.0)).then(&corner),
      &dark,
    );
  }

  kit.finish()
}
