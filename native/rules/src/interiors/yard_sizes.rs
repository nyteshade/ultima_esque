//! The sizes an open-air place's wall is built to. Mirrors
//! `renderer/interiors/yard-sizes.js`.

use super::place_side::place_side;
use crate::rules_error::RulesError;
use world::js_number::{max, round};

/// Walls at least this high, in meters, are built for defence: toothed and gated. Same
/// value as `DEFENDED`.
pub const DEFENDED: f64 = 5.0;

/// Width of the gateway in the south wall, in meters. Same value as `GATE_WIDTH`.
pub const GATE_WIDTH: f64 = 7.0;

/// Thickness of the wall round an open-air place, in meters. Same value as
/// `YARD_WALL_THICK`.
pub const YARD_WALL_THICK: f64 = 1.2;

/// How long each tooth and each gap of a parapet is, as near as the wall allows, in
/// meters. Same value as `TOOTH`.
const TOOTH: f64 = 1.1;

/// The fewest teeth and gaps, together, along a stretch of defended wall. Same value as
/// `FEWEST_TEETH`.
const FEWEST_TEETH: f64 = 2.0;

/// One stretch of the wall round an open-air place: its size and its middle, in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallStretch {
  /// Size along x.
  pub w: f64,
  /// Size along z.
  pub d: f64,
  /// Middle along x.
  pub x: f64,
  /// Middle along z.
  pub z: f64,
}

/// The teeth along the top of one stretch of wall.
#[derive(Debug, Clone, PartialEq)]
pub struct Merlons {
  /// True for a stretch that runs along x.
  pub along: bool,
  /// How long each tooth is, in meters.
  pub span: f64,
  /// Where the middle of each tooth is along the stretch, from the stretch's own
  /// middle, in meters. Empty for a wall lower than [`DEFENDED`].
  pub offsets: Vec<f64>,
}

/// Lists the stretches of wall round an open-air place `w` by `d` meters: the north
/// wall, the two sides, and the south wall to either side of the gateway.
pub fn yard_walls(w: f64, d: f64) -> [WallStretch; 5] {
  let thick = YARD_WALL_THICK;
  let side = (w - GATE_WIDTH) / 2.0;
  let stretch = |w, d, x, z| WallStretch { w, d, x, z };

  [
    stretch(w, thick, 0.0, -d / 2.0),
    stretch(thick, d, -w / 2.0, 0.0),
    stretch(thick, d, w / 2.0, 0.0),
    stretch(side, thick, -(GATE_WIDTH + side) / 2.0, d / 2.0),
    stretch(side, thick, (GATE_WIDTH + side) / 2.0, d / 2.0),
  ]
}

/// Works out the teeth along the top of a stretch of wall `sw` by `sd` meters on the
/// ground and `h` meters high. Every other one of the equal lengths the stretch is
/// divided into is a tooth, the first of them at the stretch's start.
///
/// # Errors
///
/// [`RulesError::NoSuchSide`] when either size is not a length a place may have.
pub fn merlons(sw: f64, sd: f64, h: f64) -> Result<Merlons, RulesError> {
  let along = sw >= sd;
  let length = max(
    place_side(sw, "A wall's size along x")?,
    place_side(sd, "A wall's size along z")?,
  );
  let teeth = if h >= DEFENDED {
    max(FEWEST_TEETH, round(length / TOOTH))
  } else {
    0.0
  };
  let span = length / max(1.0, teeth);
  let mut offsets = Vec::new();
  let mut index = 0.0;

  // `Array.from({ length: teeth })` makes no entries for a length that is not a number,
  // and `teeth` is at most the longest side over a tooth.
  while index < teeth {
    offsets.push((index + 0.5) * span - length / 2.0);
    index += 2.0;
  }

  Ok(Merlons {
    along,
    span,
    offsets,
  })
}
