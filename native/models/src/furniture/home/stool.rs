//! A three-legged stool.

use std::f64::consts::TAU;

use crate::math::Vec3;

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

/// Radius of a leg at the floor and at the seat, in metres. Same proportions as the
/// stool in `renderer/interiors/furniture/stool.js`.
const LEG_RADII: (f64, f64) = (0.022, 0.018);

/// Sides of a leg up close.
const LEG_SIDES: usize = 6;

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

    kit.leg(&dark_wood(), out * LEG_FOOT_AT, top, LEG_RADII, LEG_SIDES);
  }
}

/// How far the seat's edge is rounded off below and above, as the share of its radius
/// left at its underside and at its top.
const SEAT_CHAMFER: (f64, f64) = (0.9, 0.94);
