//! Where one puff of a hearth's smoke is: the rule of smoke inside a room, which is not
//! a chimney's. The browser version draws no smoke indoors, so this has no counterpart
//! there.
//!
//! A chimney's smoke is out in the wind: it leans downwind, swells to a couple of meters
//! and rises seven (`rules::interiors::smoke_puffs::puff_at`). Indoors there is no wind,
//! and a fireplace that draws takes its smoke straight up into the throat of the flue: the
//! smoke is seen only in the opening, curling up from the fire and gone under the lintel.
//! Drawn by the chimney's rule, the hearth's puffs were carried two meters out of the
//! fireplace even in still air and grown wider than the chimney breast, so flat cards of
//! smoke stood in the room, cut off in straight lines where they met the breast, the
//! mantel and the beams.

use std::f64::consts::PI;

use rules::interiors::furnishing::Point;

/// Puffs in the air above a hearth at once.
pub const HEARTH_PUFFS: u32 = 22;

/// How long a puff takes to rise from the fire to the lintel, in seconds: the draught of
/// a fireplace carries smoke up at a third of a meter a second or so.
const LIFE: f64 = 3.0;

/// How far apart in time neighbouring hearths send up their puffs, in seconds.
const HEARTH_STAGGER: f64 = 1.3;

/// How high a puff rises over its life, in meters above the foot of the flame: to just
/// under the lintel, 1.15 m above the hearthstone (`OPENING_HEIGHT` in
/// models/src/furniture/home/fireplace.rs) and 1.06 m above the flame's foot on the ash.
pub const HEARTH_RISE: f64 = 0.98;

/// How big a puff is as it leaves the fire and how much it grows by the top of its rise,
/// in meters across: never so big that a card of it, centred over the fire, reaches the
/// fireback or the jambs.
const SIZE_START: f64 = 0.12;
/// See [`SIZE_START`].
const SIZE_GROWTH: f64 = 0.3;

/// The share of its life over which a puff swells in from nothing at the fire, and the
/// share from which it thins away to nothing before the lintel.
const SWELLS_OVER: f64 = 0.15;
/// See [`SWELLS_OVER`].
const THINS_FROM: f64 = 0.6;

/// How fast a puff sways from side to side, in radians a second, and how far by the end
/// of its life, in meters: the curl of smoke in still air, a few centimeters.
const SWAY_RATE: f64 = 1.1;
/// See [`SWAY_RATE`].
const SWAY: f64 = 0.04;

/// The smallest a puff is drawn, in meters across.
const SMALLEST: f64 = 0.001;

/// One puff of a hearth's smoke: its middle and how far across it is, in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HearthPuff {
  /// Where its middle is.
  pub at: Point,
  /// How far across it is, in meters.
  pub size: f64,
}

/// Where puff `puff` (from 0 to [`HEARTH_PUFFS`] less one) of hearth `hearth` (from 0) is
/// at `seconds`, rising from the foot of the flame `flame`, and how big it is.
#[must_use]
pub fn hearth_puff_at(flame: Point, hearth: f64, puff: f64, seconds: f64) -> HearthPuff {
  let age =
    ((seconds + hearth * HEARTH_STAGGER) / LIFE + puff / f64::from(HEARTH_PUFFS)).rem_euclid(1.0);
  let swells = (age / SWELLS_OVER).min(1.0);
  let thins = ((age - THINS_FROM) / (1.0 - THINS_FROM)).clamp(0.0, 1.0);
  let size = (SIZE_START + age * SIZE_GROWTH)
    * (swells * PI / 2.0).sin()
    * (1.0 - thins * thins * (3.0 - 2.0 * thins));
  let phase = seconds * SWAY_RATE + puff + hearth;

  HearthPuff {
    at: Point::new(
      flame.x + phase.sin() * SWAY * age,
      flame.y + age * HEARTH_RISE,
      flame.z + (phase * 0.7).cos() * SWAY * age,
    ),
    size: size.max(SMALLEST),
  }
}
