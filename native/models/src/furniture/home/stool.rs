//! A three-legged stool.

use std::f64::consts::TAU;

use crate::math::{Frame, Vec3};

use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{SEAT_HEIGHT, STOOL_RADIUS};

/// Thickness of the seat, in metres: a two-inch slab, thick enough to take the legs.
const SEAT_THICKNESS: f64 = 0.045;

/// How deep the seat is dished in the middle, in metres.
const DISH: f64 = 0.008;

/// Sides of the seat up close.
const SEAT_SIDES: usize = 16;

/// Legs of a stool: three stand steady on any floor.
const LEGS: usize = 3;

/// Radius the legs enter the seat at, in metres.
const LEG_TOP_AT: f64 = 0.08;

/// Radius the legs' feet stand at, in metres: splayed out, but inside the seat's edge
/// so nobody trips on them.
const LEG_FOOT_AT: f64 = 0.14;

/// Radius of a leg at its thickest and where it enters the seat, in metres. Same
/// proportions as the stool in `renderer/interiors/furniture/stool.js`.
const LEG_RADII: (f64, f64) = (0.024, 0.018);

/// A leg's outline as the turner cuts it, each (share of its radius, share of its
/// length): a foot, a ring, a long swelling and the tenon that enters the seat.
const LEG_OUTLINE: [(f64, f64); 7] = [
  (0.7, 0.0),
  (0.9, 0.07),
  (0.6, 0.14),
  (1.0, 0.45),
  (0.65, 0.8),
  (0.8, 0.88),
  (0.75, 1.0),
];

/// Sides of a leg up close.
const LEG_SIDES: usize = 12;

/// How far up the legs the stretchers join them, as a share of their length.
const STRETCHER_AT: f64 = 0.3;

/// How thick a stretcher is beside the top of a leg.
const STRETCHER: f64 = 0.7;

/// A round three-legged stool with its seat at [`SEAT_HEIGHT`].
pub(in crate::furniture) fn stool(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let under = SEAT_HEIGHT - SEAT_THICKNESS;
  let seat = [
    (STOOL_RADIUS * SEAT_CHAMFER.0, under),
    (STOOL_RADIUS, under + SEAT_THICKNESS / 2.0),
    (STOOL_RADIUS * SEAT_CHAMFER.1, SEAT_HEIGHT),
    (0.0, SEAT_HEIGHT - DISH),
  ];

  kit.turned(&wood(), &seat, SEAT_SIDES, Vec3::ZERO);

  for leg in 0..LEGS {
    let angle = TAU * crate::number::real(leg) / crate::number::real(LEGS);
    let out = Vec3::new(angle.cos(), 0.0, angle.sin());
    let top = out * LEG_TOP_AT + Vec3::Y * (under + SEAT_THICKNESS / 2.0);

    let foot = out * LEG_FOOT_AT;
    let lean = (top - foot).unit_or(Vec3::Y);
    // A leaning leg's cut end dips at one edge: lift the foot by as much.
    let lift = LEG_RADII.0 * (1.0 - lean.y * lean.y).max(0.0).sqrt();
    let stand = Frame::along(lean, foot + Vec3::Y * lift);

    kit.within(&stand, |kit| {
      kit.spindle(
        &dark_wood(),
        &LEG_OUTLINE,
        (LEG_RADII.0, (top - foot).length() - lift),
        LEG_SIDES,
        Vec3::ZERO,
      );
    });

    // A stretcher to the next leg, a hand above the floor.
    let next = TAU * crate::number::real(leg + 1) / crate::number::real(LEGS);
    // Where a stretcher meets the leg that stands toward `toward`.
    let rung = |toward: Vec3| {
      (toward * LEG_FOOT_AT).lerp(
        toward * LEG_TOP_AT + Vec3::Y * (under + SEAT_THICKNESS / 2.0),
        STRETCHER_AT,
      )
    };

    kit.bar(
      &dark_wood(),
      rung(out),
      rung(Vec3::new(next.cos(), 0.0, next.sin())),
      LEG_RADII.1 * STRETCHER,
      LEG_SIDES / 2,
    );
  }
}

/// How far the seat's edge is rounded off below and above, as the share of its radius
/// left at its underside and at its top.
const SEAT_CHAMFER: (f64, f64) = (0.9, 0.94);
