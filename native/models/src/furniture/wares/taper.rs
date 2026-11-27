//! A candle: the wax, its drips and the wick, and the light of its flame.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::shape::lump;

use super::super::kit::Kit;
use super::super::palette::{iron, plain};

/// Colour of tallow. Same value as the candle in
/// `renderer/interiors/furniture/candle.js`.
const TALLOW: [u8; 3] = [0xef, 0xe6, 0xcf];

/// Sides of a candle up close.
const SIDES: usize = 12;

/// Radius of a run of wax down the candle's side, as a share of the candle's radius.
const DRIP: f64 = 0.32;

/// Where each drip hangs: the angle round the candle in radians, and how far down from
/// the top as a share of the candle's height.
const DRIPS: [(f64, f64); 3] = [(0.4, 0.25), (2.6, 0.5), (4.4, 0.15)];

/// How much longer than wide a drip of wax is.
const DRIP_STRETCH: f64 = 2.5;

/// How many times a drip's ball is cut finer up close: once, 80 faces.
const DRIP_CUTS: u32 = 1;

/// Height of the wick, as a share of the candle's radius.
const WICK: f64 = 0.55;

/// Thickness of the wick, as a share of its height.
const WICK_THICKNESS: f64 = 0.25;

/// Width of the flame, as a share of the candle's radius: a flame is half as wide as
/// the candle it burns on, about a centimetre on a church candle.
const FLAME_WIDTH: f64 = 0.5;

/// How much wider the candle is at its foot than at its top, where wax has pooled.
const WAX_FOOT: f64 = 1.1;

/// The paint of a tallow candle.
pub(in crate::furniture) fn tallow() -> Paint {
  plain(TALLOW)
}

/// The light of a candle standing at `at`, `radius` metres thick and `height` tall,
/// burning with a flame `flame` metres tall: marked at the foot of the flame, halfway up
/// the wick, in `color` and of `power`. Marked at every level, whether or not the candle
/// is drawn.
pub(in crate::furniture) fn taper_light(
  kit: &mut Kit,
  (at, radius, height): (Vec3, f64, f64),
  flame: f64,
  (color, power): ([u8; 3], f64),
) {
  kit.light(
    color,
    power,
    [radius * FLAME_WIDTH, flame],
    at + Vec3::Y * (height + radius * WICK / 2.0),
  );
}

/// A candle standing at `at`, `radius` metres thick and `height` tall, with runs of
/// wax down it and its wick; its flame is the renderer's, at [`taper_light`].
pub(in crate::furniture) fn taper(kit: &mut Kit, at: Vec3, radius: f64, height: f64) {
  let wax = tallow();

  kit.turned(
    &wax,
    &[(radius * WAX_FOOT, 0.0), (radius, height)],
    SIDES,
    at,
  );

  if kit.shows(radius * DRIP * 2.0) {
    for (angle, down) in DRIPS {
      let hung = at
        + Vec3::new(
          angle.cos() * radius,
          height * (1.0 - down),
          angle.sin() * radius,
        );
      let drip = lump(radius * DRIP, kit.lump_cuts(DRIP_CUTS), 0.0, 0)
        .bent(|point| Vec3::new(point.x, point.y * DRIP_STRETCH, point.z));

      kit.solid(drip.moved(hung), &wax, Shading::Round);
    }

    let wick = radius * WICK;

    kit.block(
      &iron(),
      [wick * WICK_THICKNESS, wick, wick * WICK_THICKNESS],
      at + Vec3::Y * height,
    );
  }
}
