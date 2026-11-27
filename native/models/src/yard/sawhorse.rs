//! A sawhorse: two crossed pairs of legs joined by rails, with a log in the crutch.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Kit, ROUND_SIDES};
use crate::landmark::palette::{POST_BROWN, RAIL_BROWN};

/// Length of the sawhorse between its two crosses, in metres.
const LENGTH: f64 = 0.9;

/// How far apart a cross's feet stand and how high its tips reach, in metres. The
/// legs cross at 0.6 m, so a log in the crutch lies at the height of the sawyer's
/// knee-to-hip, where a bow saw is drawn level.
const CROSS: (f64, f64) = (0.7, 0.95);

/// Width and thickness of a leg, in metres.
const LEG: (f64, f64) = (0.07, 0.045);

/// Height of the rails that join the crosses, in metres, and a rail's side.
const RAIL: (f64, f64) = (0.25, 0.045);

/// Radius and length of the log waiting in the crutch, in metres.
const LOG: (f64, f64) = (0.09, 1.5);

/// Colour of the log's bark. Same value as the logs in
/// `renderer/interiors/yard/woodpile.js`.
const BARK: [u8; 3] = [0x5a, 0x45, 0x30];

/// Builds the sawhorse, its log lying along x.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let leg = Paint::new(POST_BROWN, Surface::Wood);
  let (spread, tall) = CROSS;
  let crossing = tall / 2.0 + 0.12;

  kit.collide(Collider::rect(
    0.0,
    0.0,
    LENGTH / 2.0 + LEG.1,
    spread / 2.0,
    crossing,
  ));

  for end in [-1.0, 1.0] {
    for (number, side) in [(0.0, -1.0), (1.0, 1.0)] {
      let x = end * LENGTH / 2.0 + (number - 0.5) * LEG.1;

      kit.beam(
        Vec3::new(x, 0.0, side * spread / 2.0),
        Vec3::new(x, tall, -side * spread / 2.0 * 0.55),
        LEG.1,
        LEG.0,
        &leg,
      );
    }
  }

  if !kit.is_horizon() {
    for side in [-1.0, 1.0] {
      let z = side * spread / 2.0 * (1.0 - 1.55 * RAIL.0 / tall);

      kit.timber_at(
        [LENGTH, RAIL.1, RAIL.1],
        Vec3::new(0.0, RAIL.0, z),
        &Paint::new(RAIL_BROWN, Surface::Wood),
      );
    }
  }

  kit.rod(
    (Vec3::new(-LOG.1 / 2.0, crossing + LOG.0 * 1.3, 0.0), LOG.0),
    (
      Vec3::new(LOG.1 / 2.0, crossing + LOG.0 * 1.3, 0.0),
      LOG.0 * 0.85,
    ),
    ROUND_SIDES,
    &Paint::new(BARK, Surface::Bark),
  );
  kit.finish()
}
