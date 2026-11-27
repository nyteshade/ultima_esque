//! An earthenware jug.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::shape::tube;

use super::super::kit::Kit;

/// Radius of a jug at its belly, in metres: a gallon baluster jug is seven inches
/// across.
const BELLY: f64 = 0.09;

/// Height of a jug, in metres: medieval baluster jugs stand ten to twelve inches.
pub(in crate::furniture) const JUG_HEIGHT: f64 = 0.27;

/// The jug's outline as a potter throws it, each (share of the belly's radius, share of
/// the height): a narrow foot, a belly a third of the way up, a neck and a flared lip,
/// then the inside of the mouth down to the dark of the neck.
const OUTLINE: [(f64, f64); 8] = [
  (0.55, 0.0),
  (0.95, 0.2),
  (1.0, 0.38),
  (0.62, 0.72),
  (0.5, 0.88),
  (0.62, 1.0),
  (0.42, 0.97),
  (0.0, 0.9),
];

/// Sides of a jug up close.
const SIDES: usize = 18;

/// Radius of the handle, in metres: a pulled strap of clay a thumb thick.
const HANDLE: f64 = 0.011;

/// How far the handle stands out beyond the belly, as a share of the belly's radius.
const HANDLE_REACH: f64 = 1.25;

/// Sides of the handle.
const HANDLE_SIDES: usize = 6;

/// A jug of `paint` standing at `at`, its handle to the east.
pub(in crate::furniture) fn jug(kit: &mut Kit, paint: &Paint, at: Vec3) {
  if !kit.shows(JUG_HEIGHT) {
    return;
  }

  kit.spindle(paint, &OUTLINE, (BELLY, JUG_HEIGHT), SIDES, at);

  if kit.shows(HANDLE * 2.0) {
    let point = |out: f64, share: f64| at + Vec3::new(BELLY * out, JUG_HEIGHT * share, 0.0);
    let path = [
      (point(HANDLE_START.0, HANDLE_START.1), HANDLE),
      (point(HANDLE_REACH, HANDLE_START.1), HANDLE),
      (
        point(HANDLE_REACH, HANDLE_END.1 + HANDLE_START.1 / 2.0),
        HANDLE,
      ),
      (point(HANDLE_END.0, HANDLE_END.1), HANDLE),
    ];

    kit.solid(
      tube(&path, kit.fair_sides(HANDLE_SIDES)),
      paint,
      Shading::Soft,
    );
  }
}

/// Where the handle springs from the neck: its share of the belly's radius out from the
/// axis, and of the height up.
const HANDLE_START: (f64, f64) = (0.45, 0.86);

/// Where the handle comes back to the belly, as the same shares.
const HANDLE_END: (f64, f64) = (0.9, 0.42);
