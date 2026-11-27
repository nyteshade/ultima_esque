//! A ladder leaning against a wall.

use crate::math::Vec3;
use crate::number::{real, whole};

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::wood;
use super::super::piece::Piece;

/// How far a ladder's foot stands out from the wall for each metre it rises: a quarter,
/// the rule of setting a ladder one out for four up.
const LEAN: f64 = 0.25;

/// Width of a ladder over its stiles, in metres: sixteen inches, a builder's ladder.
const WIDTH: f64 = 0.42;

/// Half the thickness of a stile across its corners, in metres: a cleft ash pole
/// squared to two inches.
const STILE: f64 = 0.032;

/// Sides of a stile: squared timber, at every level, so its outline never changes.
const STILE_SIDES: usize = 4;

/// Radius of a rung, in metres: an inch and a quarter of oak.
const RUNG: f64 = 0.016;

/// Sides of a rung up close.
const RUNG_SIDES: usize = 8;

/// How far apart the rungs are up the ladder, in metres: a foot, the usual step of a
/// builder's ladder.
const RUNG_PITCH: f64 = 0.3;

/// How far the rungs stand out beyond the stiles, in metres: a through tenon, wedged.
const RUNG_THROUGH: f64 = 0.012;

/// The room a ladder that reaches `height` metres takes.
pub(in crate::furniture) fn ladder_extent(height: f64) -> Extent {
  Extent::floor(
    WIDTH + RUNG_THROUGH * 2.0,
    height * LEAN + STILE * 2.0,
    height,
  )
}

/// A ladder leaning on the wall to the north and reaching `height` metres up it: two
/// pole stiles and a rung every [`RUNG_PITCH`].
pub(in crate::furniture) fn ladder(kit: &mut Kit, piece: &Piece, height: f64) {
  let extent = piece.extent();
  let run = extent.half_depth - STILE;
  // A leaning pole's cut ends dip and rise by this much beyond its axis.
  let slope = (1.0 + LEAN * LEAN).sqrt();
  let tilt = STILE * LEAN / slope;
  let (foot_y, top_y) = (tilt, height - tilt);
  let at = |x: f64, y: f64| {
    let share = (y - foot_y) / (top_y - foot_y);

    Vec3::new(x, y, run - share * 2.0 * run)
  };
  let stile_x = WIDTH / 2.0 - STILE;

  for side in [-1.0, 1.0] {
    kit.bar(
      &wood(),
      at(side * stile_x, foot_y),
      at(side * stile_x, top_y),
      STILE,
      STILE_SIDES,
    );
  }

  if kit.is_stand_in() {
    return;
  }

  let rungs = whole((height - RUNG_PITCH) / RUNG_PITCH);

  for rung in 1..=rungs {
    let y = RUNG_PITCH * real(rung);

    kit.bar(
      &wood(),
      at(-extent.half_width, y),
      at(extent.half_width, y),
      RUNG,
      RUNG_SIDES,
    );
  }
}
