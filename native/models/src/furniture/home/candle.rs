//! A candle in a dish.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::lump;

use super::super::kit::Kit;
use super::super::palette::{iron, plain};
use super::super::piece::Piece;
use super::super::piece_extent::{CANDLE_HEIGHT, CANDLE_RADIUS};

/// Colour of the dish. Same value as the dish in
/// `renderer/interiors/furniture/candle.js`.
const DISH: [u8; 3] = [0x8a, 0x7a, 0x4a];

/// Colour of tallow. Same value as the candle in candle.js.
const TALLOW: [u8; 3] = [0xef, 0xe6, 0xcf];

/// Colour of the candle's light. Same value as in candle.js.
const LIGHT: [u8; 3] = [0xff, 0xc2, 0x7a];

/// Strength of the candle's light. Same value as in candle.js.
const LIGHT_POWER: f64 = 1.6;

/// Height of the dish's rim, in metres.
const DISH_RIM: f64 = 0.02;

/// Radius of the candle, in metres. Same value as in candle.js, near enough.
const WAX_RADIUS: f64 = 0.022;

/// Height of the top of the candle above the table, in metres. Same value as in
/// candle.js: a candle half burnt down.
const WAX_TOP: f64 = 0.17;

/// Sides of the dish and the candle up close.
const SIDES: usize = 12;

/// Radius of a run of wax down the candle's side, in metres.
const DRIP: f64 = 0.007;

/// Where each drip hangs: the angle round the candle in radians, and how far down from
/// the top as a share of the candle's height.
const DRIPS: [(f64, f64); 3] = [(0.4, 0.25), (2.6, 0.5), (4.4, 0.15)];

/// Height of the wick, in metres.
const WICK: f64 = 0.012;

/// Radius of the flame's belly, in metres: a candle flame is under an inch across.
const FLAME_RADIUS: f64 = 0.012;

/// A candle in a dish, standing on y = 0, burning.
pub(in crate::furniture) fn candle(kit: &mut Kit, _piece: &Piece) {
  kit.light(LIGHT, LIGHT_POWER, Vec3::Y * CANDLE_HEIGHT);

  if kit.is_stand_in() {
    kit.block(
      &plain(TALLOW),
      [WAX_RADIUS * 2.0, WAX_TOP, WAX_RADIUS * 2.0],
      Vec3::ZERO,
    );

    return;
  }

  kit.turned_to(
    &plain(DISH).on(crate::mesh::Surface::Metal),
    &DISH_OUTLINE,
    (CANDLE_RADIUS, DISH_RIM),
    SIDES,
    Vec3::ZERO,
  );
  kit.turned(
    &plain(TALLOW),
    &[
      (WAX_RADIUS * WAX_FOOT, DISH_RIM * DISH_OUTLINE[DISH_FLOOR].1),
      (WAX_RADIUS, WAX_TOP),
    ],
    SIDES,
    Vec3::ZERO,
  );

  if kit.shows(DRIP * 2.0) {
    for (angle, down) in DRIPS {
      let at = Vec3::new(
        angle.cos() * WAX_RADIUS,
        WAX_TOP * (1.0 - down),
        angle.sin() * WAX_RADIUS,
      );
      let drip = lump(DRIP, DRIP_CUTS, 0.0, 0)
        .bent(|point| Vec3::new(point.x, point.y * DRIP_STRETCH, point.z));

      kit.solid(drip.moved(at), &plain(TALLOW), Shading::Round);
    }

    kit.block(
      &iron(),
      [WICK * WICK_THICKNESS, WICK, WICK * WICK_THICKNESS],
      Vec3::Y * WAX_TOP,
    );
  }

  kit.flame(
    Vec3::Y * (WAX_TOP + WICK / 2.0),
    FLAME_RADIUS,
    CANDLE_HEIGHT - WAX_TOP - WICK / 2.0,
  );
}

/// How much longer than wide a drip of wax is.
const DRIP_STRETCH: f64 = 2.5;

/// The dish's outline as (share of its radius, share of its rim's height): a foot, a
/// flaring rim and a shallow hollow.
const DISH_OUTLINE: [(f64, f64); 5] = [(0.7, 0.0), (1.0, 1.0), (0.85, 1.0), (0.6, 0.5), (0.0, 0.5)];

/// Which point of [`DISH_OUTLINE`] is the floor of the dish, where the candle stands.
const DISH_FLOOR: usize = 3;

/// How much wider the candle is at its foot than at its top, where wax has pooled.
const WAX_FOOT: f64 = 1.1;

/// Thickness of the wick, as a share of its height.
const WICK_THICKNESS: f64 = 0.25;

/// How many times a drip's ball is cut finer: once, 80 faces.
const DRIP_CUTS: u32 = 1;
