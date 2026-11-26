//! A stone bench to sit on.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::bevel_block;

use crate::landmark::kit::Kit;
use crate::landmark::palette::{GREY_STONE, STONE_MOTTLE};

/// Length of the seat, in metres. Same value as in `renderer/interiors/yard/seat.js`:
/// room for three.
const LENGTH: f64 = 2.0;

/// Depth of the seat, front to back, in metres: 0.45, a thigh's length. (seat.js has
/// 0.6, which leaves the feet dangling.)
const DEPTH: f64 = 0.45;

/// Height of the seat's top, in metres: 0.45, the length of a shin. (seat.js has 0.57.)
const HEIGHT: f64 = 0.45;

/// Thickness of the seat's slab, in metres. Same value as in seat.js.
const SLAB: f64 = 0.14;

/// Width of each of the two blocks the slab rests on, in metres. Same value as in
/// seat.js.
const LEG: f64 = 0.3;

/// How far each leg stands from the middle, in metres. Same value as in seat.js.
const LEG_ASIDE: f64 = 0.7;

/// Height of the back's top, in metres: 0.9, under the shoulder blades.
const BACK_TOP: f64 = 0.9;

/// Thickness of the back, in metres.
const BACK: f64 = 0.1;

/// How far the slab's edges are worn round, in metres.
const WEAR: f64 = 0.015;

/// Colour of the slab. Same value as in seat.js.
const SLAB_STONE: [u8; 3] = [0xb3, 0xae, 0xa2];

/// Builds a seat facing south, with a back along its north edge if `backed`.
pub(super) fn build(backed: bool, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let slab = Paint::new(SLAB_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let legs = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let top = if backed { BACK_TOP } else { HEIGHT };
  let behind = Vec3::Z * (-DEPTH / 2.0 + BACK / 2.0);

  kit.collide(Collider::rect(0.0, 0.0, LENGTH / 2.0, DEPTH / 2.0, top));

  if kit.is_horizon() {
    kit.boxed([LENGTH, HEIGHT, DEPTH], Vec3::ZERO, &slab);

    if backed {
      kit.boxed(
        [LENGTH, BACK_TOP - HEIGHT, BACK],
        behind + Vec3::Y * HEIGHT,
        &slab,
      );
    }

    return kit.finish();
  }

  let seat = if kit.detail().is_near() {
    bevel_block(LENGTH, SLAB, DEPTH, WEAR)
  } else {
    crate::shape::block(LENGTH, SLAB, DEPTH)
  };

  kit.add(&seat.moved(Vec3::Y * (HEIGHT - SLAB)), &slab, Shading::Flat);

  for side in [-1.0, 1.0] {
    kit.boxed(
      [LEG, HEIGHT - SLAB, DEPTH - WEAR * 2.0],
      Vec3::X * (side * LEG_ASIDE),
      &legs,
    );
  }

  if backed {
    kit.boxed(
      [LENGTH, BACK_TOP - HEIGHT, BACK],
      behind + Vec3::Y * HEIGHT,
      &slab,
    );
  }

  kit.finish()
}
