//! A stone bench: a slab on two shaped blocks, with or without a back.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::prism;

use crate::landmark::kit::Kit;
use crate::landmark::palette::{DAIS_STONE, STONE_MOTTLE};

/// Length of the seat, in metres. Same value as in `renderer/interiors/yard/seat.js`:
/// room for three.
const LENGTH: f64 = 2.0;

/// Depth of the seat, front to back, in metres: 0.45, a thigh's length. (seat.js has
/// 0.6, which leaves the feet dangling.)
const DEPTH: f64 = 0.45;

/// Height of the seat's top, in metres: 0.45, the length of a shin. (seat.js has 0.57.)
const HEIGHT: f64 = 0.45;

/// Thickness of the seat's slab, in metres: 4 in of stone spans the 1.1 m between
/// its blocks. (seat.js has 0.14.)
const SLAB: f64 = 0.1;

/// Width of each of the two blocks the slab rests on, in metres. Same value as in
/// seat.js.
const LEG: f64 = 0.3;

/// How far each leg stands from the middle, in metres. Same value as in seat.js.
const LEG_ASIDE: f64 = 0.7;

/// Height of the back's top, in metres: 0.9, under the shoulder blades.
const BACK_TOP: f64 = 0.9;

/// Thickness of the back, in metres.
const BACK: f64 = 0.1;

/// How the stone is dressed: tool marks 7 cm apart and 2 mm deep, so the bench keeps
/// its measures to within its tooling.
const DRESSED: (f64, f64) = (0.07, 0.002);

/// Colour of the slab. Same value as in seat.js.
const SLAB_STONE: [u8; 3] = [0xb3, 0xae, 0xa2];

/// Seed of the tooling. Any fixed number serves.
const SEED: u32 = 6_201;

/// Builds a seat facing south, with a back along its north edge if `backed`.
pub(super) fn build(backed: bool, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let slab = Paint::new(SLAB_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let block = Paint::new(DAIS_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let top = if backed { BACK_TOP } else { HEIGHT };

  kit.collide(Collider::rect(0.0, 0.0, LENGTH / 2.0, DEPTH / 2.0, top));

  if kit.is_horizon() {
    kit.boxed([LENGTH, HEIGHT, DEPTH], Vec3::ZERO, &slab);
  } else {
    kit.hewn_at(
      [LENGTH, SLAB - DRESSED.1, DEPTH - 2.0 * DRESSED.1],
      Vec3::Y * (HEIGHT - SLAB),
      DRESSED,
      &slab,
      SEED,
    );

    for side in [-1.0, 1.0] {
      // Each block is waisted: cut to a scroll's outline, seen from the end.
      let (half, tall) = (DEPTH / 2.0 - 0.04, HEIGHT - SLAB);
      let outline = [
        (-half, 0.0),
        (half, 0.0),
        (half, tall * 0.18),
        (half * 0.62, tall * 0.4),
        (half * 0.62, tall * 0.7),
        (half * 0.95, tall),
        (-half * 0.95, tall),
        (-half * 0.62, tall * 0.7),
        (-half * 0.62, tall * 0.4),
        (-half, tall * 0.18),
      ];
      let x = side * LEG_ASIDE;

      kit.add(
        &prism(
          &outline,
          Vec3::X * (x - LEG / 2.0),
          Vec3::X * (x + LEG / 2.0),
          Vec3::Y,
        ),
        &block,
        Shading::Flat,
      );
    }
  }

  if backed {
    let from = Vec3::new(0.0, HEIGHT, -DEPTH / 2.0 + BACK / 2.0 + DRESSED.1);

    if kit.is_horizon() {
      kit.boxed([LENGTH, BACK_TOP - HEIGHT, BACK], from, &slab);
    } else {
      kit.hewn_at(
        [LENGTH, BACK_TOP - HEIGHT - DRESSED.1, BACK],
        from,
        DRESSED,
        &slab,
        SEED + 1,
      );
    }
  }

  kit.finish()
}
