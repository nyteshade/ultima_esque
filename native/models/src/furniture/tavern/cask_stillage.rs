//! A cask laid on a stillage, tapped.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};

use super::super::extent::Extent;
use super::super::home::cask;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{BARREL_HEIGHT, BARREL_RADIUS};

/// Height of the cask's underside above the floor, in metres: room to hold a jug under
/// the tap, which stands a foot and a half up.
const LIFT: f64 = 0.45;

/// Width of the stillage, in metres: the cask's bilge and a hand each side.
const WIDTH: f64 = 0.8;

/// How far the tap stands out from the cask's head, in metres.
const TAP_REACH: f64 = 0.11;

/// Length of the stillage, in metres: the cask and its tap.
const LENGTH: f64 = BARREL_HEIGHT + TAP_REACH;

/// Side of the stillage's four legs and its rails, in metres: three-inch stock.
const TIMBER: f64 = 0.075;

/// How far in from each end of the cask a bearer crosses under it, as a share of its
/// length: under the quarter hoops, where a cask is strongest.
const BEARER_AT: f64 = 0.22;

/// Height of the wedges that keep the cask from rolling, in metres.
const CHOCK: f64 = 0.09;

/// Radius of the tap's barrel at the cask and at its spout, in metres: a turned wooden
/// spigot, tapering.
const TAP: (f64, f64) = (0.02, 0.013);

/// How far up the head the tap is driven, as a share of the head's radius below its
/// middle: low, so the cask drains.
const TAP_LOW: f64 = 0.7;

/// The tap's key: its radius and its height, in metres.
const KEY: (f64, f64) = (0.008, 0.07);

/// Sides of the tap up close.
const TAP_SIDES: usize = 10;

/// The room a cask on its stillage takes.
pub(in crate::furniture) fn cask_stillage_extent() -> Extent {
  Extent::floor(WIDTH, LENGTH, LIFT + BARREL_RADIUS * 2.0)
}

/// A cask lying on a stillage with its tapped head to the south: a frame of four legs
/// and two rails, two bearers with wedges, the cask with its bung uppermost, and a
/// wooden tap low in its head.
pub(in crate::furniture) fn cask_stillage(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let back = -LENGTH / 2.0;
  let axis = LIFT + BARREL_RADIUS;
  let rail_top = LIFT - CHOCK / 2.0;
  let leg_x = (WIDTH - TIMBER) / 2.0;

  for end in [BEARER_AT, 1.0 - BEARER_AT] {
    let z = back + BARREL_HEIGHT * end;

    for side in [-1.0, 1.0] {
      kit.worn(
        &dark_wood(),
        [TIMBER, rail_top - TIMBER, TIMBER],
        Vec3::new(side * leg_x, 0.0, z),
      );
      // A wedge each side of the cask, under its curve.
      kit.worn(
        &dark_wood(),
        [WIDTH / 2.0 - CHOCK_INSET, CHOCK, TIMBER],
        Vec3::new(side * (WIDTH / 4.0 + CHOCK_INSET / 2.0), rail_top, z),
      );
    }

    kit.worn(
      &dark_wood(),
      [WIDTH, TIMBER, TIMBER],
      Vec3::new(0.0, rail_top - TIMBER, z),
    );
  }

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [
        TIMBER / 2.0,
        TIMBER,
        BARREL_HEIGHT * (1.0 - BEARER_AT * 2.0) - TIMBER,
      ],
      Vec3::new(side * leg_x, LIFT / 3.0, back + BARREL_HEIGHT / 2.0),
    );
  }

  // The cask is built standing with its bung to the south; lay it over so its top head
  // looks south and its bung looks up.
  let laid = Frame::IDENTITY
    .turned_y(std::f64::consts::PI)
    .turned_about(Vec3::X, FRAC_PI_2)
    .moved(Vec3::new(0.0, axis, back));

  kit.within(&laid, cask);

  if kit.shows(TAP.0 * 2.0) {
    let head = back + BARREL_HEIGHT - HEAD_INSET;
    let tap_y = axis - BARREL_RADIUS * HEAD_SHARE * TAP_LOW;
    let from = Vec3::new(0.0, tap_y, head);
    let to = Vec3::new(0.0, tap_y, LENGTH / 2.0);

    kit.rod(&wood(), from, to, TAP, TAP_SIDES);
    kit.rod(
      &wood(),
      from.lerp(to, KEY_AT) - Vec3::Y * TAP.0,
      from.lerp(to, KEY_AT) + Vec3::Y * KEY.1,
      (KEY.0, KEY.0),
      TAP_SIDES,
    );
  }
}

/// How far in from the bearer's middle a wedge starts, in metres: where the cask's
/// curve comes down to the rail.
const CHOCK_INSET: f64 = 0.16;

/// How far the head is set in from the end of the staves, in metres: the chime, as in
/// the barrel's own builder, and the head's thickness.
const HEAD_INSET: f64 = 0.04;

/// The head's radius as a share of the room the cask is given. Same proportion as the
/// barrel's own head.
const HEAD_SHARE: f64 = 0.8;

/// How far along the tap its key stands, as a share of its length.
const KEY_AT: f64 = 0.6;
