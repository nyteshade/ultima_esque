//! A pewter mug.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::tube;

use super::super::kit::Kit;
use super::super::palette::pewter;

/// Radius of a mug at its foot, in metres: a pint tankard is three and a half inches
/// across the base.
const FOOT: f64 = 0.044;

/// Radius of a mug at its lip, in metres: tankards taper to about three inches.
const LIP: f64 = 0.037;

/// Height of a mug, in metres: a pint tankard stands five inches.
pub(in crate::furniture) const MUG_HEIGHT: f64 = 0.125;

/// Thickness of a mug's wall and floor, in metres: cast pewter, drawn thick enough for
/// its lip to be seen.
const WALL: f64 = 0.005;

/// Sides of a mug up close.
const SIDES: usize = 16;

/// Radius of the handle's strap, in metres.
const STRAP: f64 = 0.006;

/// How far the handle stands out from the mug's side, in metres: room for three fingers.
const GRIP: f64 = 0.032;

/// Where the handle joins the mug, as shares of its height.
const JOINS: (f64, f64) = (0.2, 0.85);

/// Sides of the handle's strap.
const STRAP_SIDES: usize = 6;

/// A pewter mug standing at `at`, its handle to the east.
pub(in crate::furniture) fn mug(kit: &mut Kit, at: Vec3) {
  // By its width, not its height: a mug is a dot before it is a short line.
  if !kit.shows(FOOT * 2.0) {
    return;
  }

  kit.turned(
    &pewter(),
    &[
      (FOOT, 0.0),
      (LIP, MUG_HEIGHT),
      (LIP - WALL, MUG_HEIGHT),
      (FOOT - WALL * 2.0, WALL),
      (0.0, WALL),
    ],
    SIDES,
    at,
  );

  if kit.shows(STRAP * 2.0) {
    let side = |share: f64| FOOT + (LIP - FOOT) * share - STRAP;
    let point = |out: f64, share: f64| at + Vec3::new(out, MUG_HEIGHT * share, 0.0);
    let path = [
      (point(side(JOINS.0), JOINS.0), STRAP),
      (
        point(FOOT + GRIP, JOINS.0 + (JOINS.1 - JOINS.0) / 4.0),
        STRAP,
      ),
      (point(FOOT + GRIP, JOINS.1), STRAP),
      (point(side(JOINS.1), JOINS.1), STRAP),
    ];

    kit.solid(
      tube(&path, kit.fair_sides(STRAP_SIDES)),
      &pewter(),
      Shading::Soft,
    );
  }
}
