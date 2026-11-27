//! A cresset: an iron fire basket on a pole, to light a yard or a wall-walk.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, MarkerKind, Model};
use crate::number::real;
use crate::shape::torus;

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{IRON, POST_BROWN};

/// Height of the basket's foot, in metres: 7 ft, above a man's head so the fire
/// lights the ground and does not blind him.
const POLE: f64 = 2.15;

/// Radius of the pole at its foot and under the basket, in metres.
const POLE_RADIUS: (f64, f64) = (0.05, 0.035);

/// Radius of the basket at its foot and its rim, and its height, in metres: it
/// holds a peck of pitched rope or pine knots.
const BASKET: (f64, f64, f64) = (0.1, 0.19, 0.3);

/// How many upright bars the basket has.
const BARS: usize = 8;

/// Radius of the basket's iron, in metres.
const BAR: f64 = 0.008;

/// Colour of the burning coals.
const EMBER: [u8; 3] = [0xff, 0x8a, 0x2a];

/// Colour of the cresset's light. Same value as the lamp's in
/// `renderer/interiors/yard/lamp.js`, a little redder.
const LIGHT: [u8; 3] = [0xff, 0xa8, 0x5a];

/// How strong the light is, in the browser version's point-light units: a brazier,
/// between a candle (1.6) and a hearth (13).
const POWER: f64 = 7.0;

/// How far the heap of burning pine knots reaches across the basket, as a share of
/// the rim's radius.
const HEAP: f64 = 0.85;

/// Height of the flames over the heap, in metres: pine knots and pitched rope burn
/// tall and smoky, about half a metre.
const FLAMES: f64 = 0.5;

/// Seed of the coals. Any fixed number serves.
const SEED: u32 = 8_101;

/// Builds the cresset.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let iron = Paint::new(IRON, Surface::Metal);
  let (foot, rim, tall) = BASKET;

  kit.collide(Collider::round(0.0, 0.0, POLE_RADIUS.0, POLE));
  // The flames rise from the heap at the basket's rim, as wide as the heap.
  kit.mark(
    MarkerKind::Light {
      color: LIGHT,
      power: POWER,
      flame: [rim * 2.0 * HEAP, FLAMES],
    },
    Vec3::Y * (POLE + tall),
  );
  kit.rod(
    (Vec3::ZERO, POLE_RADIUS.0),
    (Vec3::Y * POLE, POLE_RADIUS.1),
    ROUND_SIDES,
    &Paint::new(POST_BROWN, Surface::Wood),
  );
  // The fire: a heap of coals filling the basket.
  kit.rock(
    1.0,
    2,
    0.25,
    SEED,
    &Frame::IDENTITY
      .scaled(Vec3::new(rim * HEAP, tall * 0.55, rim * HEAP))
      .moved(Vec3::Y * (POLE + tall * 0.6)),
    &Paint::new(EMBER, Surface::Glow),
  );

  if kit.is_horizon() {
    return kit.finish();
  }

  for bar in 0..BARS {
    let out = Vec3::X.turned_y(TAU * real(bar) / real(BARS));

    kit.rod(
      (out * foot + Vec3::Y * POLE, BAR),
      (out * rim + Vec3::Y * (POLE + tall), BAR),
      THIN_SIDES,
      &iron,
    );
  }

  if kit.is_close() {
    for (radius, height) in [(foot, 0.0), ((foot + rim) / 2.0, tall / 2.0), (rim, tall)] {
      kit.add(
        &torus(radius, BAR, kit.sides(ROUND_SIDES * 2), 4).moved(Vec3::Y * (POLE + height)),
        &iron,
        Shading::Soft,
      );
    }
  }

  kit.finish()
}
