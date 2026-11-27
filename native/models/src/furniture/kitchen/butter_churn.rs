//! A plunge churn.

use crate::math::Vec3;

use super::super::extent::Extent;
use super::super::home::{STAVED_HOOP, staved};
use super::super::kit::Kit;
use super::super::palette::{pale_wood, wood};
use super::super::piece::Piece;

/// Radius of the churn at its foot, in metres: a three-gallon churn is a foot across
/// at the floor.
const FOOT: f64 = 0.16;

/// Radius of the churn at its mouth, in metres: drawn in, so the cream does not slop.
const MOUTH: f64 = 0.105;

/// Height of the churn's staves, in metres: two feet.
const HEIGHT: f64 = 0.62;

/// How many staves the churn has.
const STAVES: usize = 18;

/// Where its hoops sit, as shares of its height.
const HOOPS: [f64; 3] = [0.1, 0.5, 0.9];

/// The lid: how far it overhangs the mouth and its thickness, in metres.
const LID: (f64, f64) = (0.012, 0.03);

/// The dasher's staff: its radius and how far it stands over the lid, in metres. The
/// staff is as long as the churn is tall, so half of it shows with the dasher down.
const STAFF: (f64, f64) = (0.014, 0.42);

/// Sides of the staff up close.
const STAFF_SIDES: usize = 8;

/// The room a butter churn takes.
pub(in crate::furniture) fn butter_churn_extent() -> Extent {
  Extent::round(FOOT + STAVED_HOOP, HEIGHT + LID.1 + STAFF.1)
}

/// A plunge churn: a tall staved vessel drawn in to its mouth, a turned lid, and the
/// dasher's staff standing through it.
pub(in crate::furniture) fn butter_churn(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.block(
      &wood(),
      [FOOT * 2.0, HEIGHT + LID.1, FOOT * 2.0],
      Vec3::ZERO,
    );
    kit.block(
      &pale_wood(),
      [STAFF.0 * 2.0, piece.extent().height, STAFF.0 * 2.0],
      Vec3::ZERO,
    );

    return;
  }

  staved(kit, (FOOT, MOUTH), HEIGHT, STAVES, &HOOPS);
  kit.turned(
    &pale_wood(),
    &[
      (MOUTH + LID.0, 0.0),
      (MOUTH + LID.0, LID.1 * LID_EDGE),
      (MOUTH * LID_CROWN, LID.1),
      (STAFF.0, LID.1),
    ],
    STAVES,
    Vec3::Y * HEIGHT,
  );
  kit.bar(
    &pale_wood(),
    Vec3::Y * (HEIGHT + LID.1 / 2.0),
    Vec3::Y * (HEIGHT + LID.1 + STAFF.1),
    STAFF.0,
    STAFF_SIDES,
  );
}

/// How far up the lid's thickness its upright edge ends and its crown begins.
const LID_EDGE: f64 = 0.5;

/// The radius of the flat crown of the lid, as a share of the mouth's.
const LID_CROWN: f64 = 0.6;
