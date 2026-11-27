//! A pole ladder, leaning.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};

use crate::landmark::kit::{Kit, THIN_SIDES};
use crate::landmark::palette::{POLE_BROWN, RAIL_BROWN};

/// How far out the foot of a ladder stands for each metre its top is up: a quarter,
/// the old rule (one out for four up), which leans it at 76°.
const LEAN: f64 = 0.25;

/// Half the width between the stiles at the foot and at the top, in metres: a pole
/// ladder is split from one tapering pole, so it narrows upward.
const HALF_WIDTH: (f64, f64) = (0.23, 0.17);

/// Width and thickness of a stile, in metres: half of a 3.5 in pole.
const STILE: (f64, f64) = (0.045, 0.075);

/// How far apart the rungs are, in metres: 10 in, the step a loaded man can take.
const RUNG_APART: f64 = 0.255;

/// Radius of a rung, in metres: cleft oak, an inch and a quarter.
const RUNG: f64 = 0.016;

/// The least a ladder is tall, in metres: two rungs.
const LEAST: f64 = 0.6;

/// Builds a ladder that reaches `height` metres up, its foot to the south and its top
/// leaning to the north.
pub(super) fn build(height: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let height = height.max(LEAST);
  let out = height * LEAN;
  let stile = Paint::new(POLE_BROWN, Surface::Wood);
  let at = |share: f64, side: f64| {
    Vec3::new(
      side * (HALF_WIDTH.0 + (HALF_WIDTH.1 - HALF_WIDTH.0) * share),
      height * share,
      out * (0.5 - share),
    )
  };

  kit.collide(Collider::rect(0.0, 0.0, HALF_WIDTH.0, out / 2.0, height));

  for side in [-1.0, 1.0] {
    kit.beam(at(0.0, side), at(1.0, side), STILE.0, STILE.1, &stile);
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  let rungs = whole(height / RUNG_APART);

  for rung in 1..rungs {
    let share = real(rung) / real(rungs);

    if kit.is_close() {
      kit.rod(
        (at(share, -1.0), RUNG),
        (at(share, 1.0), RUNG),
        THIN_SIDES,
        &Paint::new(RAIL_BROWN, Surface::Wood),
      );
    } else if rung % 2 == 1 {
      // From far off every other rung, twice as thick, covers what all of them did.
      kit.rod(
        (at(share, -1.0), RUNG * 2.0),
        (at(share, 1.0), RUNG * 2.0),
        THIN_SIDES,
        &Paint::new(RAIL_BROWN, Surface::Wood),
      );
    }
  }

  kit.finish()
}
