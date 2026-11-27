//! A long stone horse trough raised on two stone bearers, with an overflow lip.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Basin, Kit};
use crate::landmark::palette::{FIELD_STONE, GREY_STONE, STONE_MOTTLE};

use super::trough::{PICKED, water};

/// The trough, in metres: 2.4 m long, 0.45 m deep and 0.65 m wide outside. A horse
/// drinks most easily with its head a little below the withers, so the rim of a
/// roadside horse trough stands 0.7 to 0.8 m up, and two horses drink abreast from
/// one about 8 ft long.
const TROUGH: Basin = Basin {
  size: [2.4, 0.45, 0.65],
  wall: 0.1,
  floor: 0.12,
  corner: 0.08,
  rough: PICKED,
};

/// Height of the trough's underside, in metres: with its depth the rim is 0.75 m up.
const RAISED: f64 = 0.3;

/// The two bearers the trough lies on: size (along x, up, along z) in metres.
const BEARER: [f64; 3] = [0.3, RAISED, 0.7];

/// How far in from each end of the trough a bearer's middle is, in metres.
const BEARER_IN: f64 = 0.4;

/// The step a child or a dog drinks from, along the front: size in metres.
const STEP: [f64; 3] = [1.2, 0.16, 0.3];

/// Seed of the pick marks. Any fixed number serves.
const SEED: u32 = 7_102;

/// Builds the horse trough.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let dark = Paint::new(FIELD_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let [long, tall, wide] = TROUGH.size;
  let base = Vec3::Y * RAISED;

  kit.collide(Collider::rect(
    0.0,
    0.0,
    long / 2.0,
    wide / 2.0,
    RAISED + tall,
  ));

  if kit.is_horizon() {
    kit.boxed([long, RAISED + tall, wide], Vec3::ZERO, &stone);

    return kit.finish();
  }

  for (number, side) in [(0, -1.0), (1, 1.0)] {
    kit.hewn_at(
      BEARER,
      Vec3::X * (side * (long / 2.0 - BEARER_IN)),
      PICKED,
      &dark,
      SEED + number,
    );
  }

  kit.hewn_at(
    STEP,
    Vec3::Z * (wide / 2.0 + STEP[2] / 2.0),
    PICKED,
    &dark,
    SEED + 2,
  );
  kit.collide(Collider::rect(
    0.0,
    wide / 2.0 + STEP[2] / 2.0,
    STEP[0] / 2.0,
    STEP[2] / 2.0,
    STEP[1],
  ));
  kit.basin(&TROUGH, base, &stone, SEED + 3);
  water(&mut kit, &TROUGH, base);
  kit.finish()
}
