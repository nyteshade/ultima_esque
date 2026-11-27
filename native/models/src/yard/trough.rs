//! A stone water trough, hewn from one block, for the beasts of a yard.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Basin, Kit};
use crate::landmark::palette::{GREY_STONE, STONE_MOTTLE, WATER};

/// The trough, in metres: 1.3 m long, 0.42 m high and 0.55 m wide outside, its wall
/// 9 cm and its floor 12 cm thick. Surviving farmyard troughs cut from one block of
/// gritstone or granite run 1 to 1.8 m long and 35 to 50 cm high, low enough for sheep
/// and pigs to drink over the rim.
pub(super) const TROUGH: Basin = Basin {
  size: [1.3, 0.42, 0.55],
  wall: 0.09,
  floor: 0.12,
  corner: 0.1,
  rough: PICKED,
};

/// How the stone is dressed: pick marks about 6 cm apart and up to 7 mm deep.
pub(super) const PICKED: (f64, f64) = (0.06, 0.007);

/// How far below the rim the water stands, in metres.
pub(super) const WATER_DOWN: f64 = 0.06;

/// How far the water stands proud of a basin drawn as a solid block, in metres.
const SKIN: f64 = 0.004;

/// Seed of the pick marks. Any fixed number serves.
const SEED: u32 = 7_101;

/// Adds the water of a basin whose underside's middle is at `base`: a still surface a
/// little under the rim.
pub(super) fn water(kit: &mut Kit, basin: &Basin, base: Vec3) {
  let [long, tall, wide] = basin.size;

  // Where the basin is drawn as a solid block the water lies on top of it, a hair
  // proud, so that it is still water seen from above.
  let top = if kit.is_close() {
    tall - WATER_DOWN
  } else {
    tall + SKIN
  };

  kit.boxed(
    [
      long - basin.wall * 2.0,
      top - basin.floor,
      wide - basin.wall * 2.0,
    ],
    base + Vec3::Y * basin.floor,
    &Paint::new(WATER, Surface::Water),
  );
}

/// Builds the trough.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let [long, tall, wide] = TROUGH.size;

  kit.collide(Collider::rect(0.0, 0.0, long / 2.0, wide / 2.0, tall));
  kit.basin(&TROUGH, Vec3::ZERO, &stone, SEED);
  water(&mut kit, &TROUGH, Vec3::ZERO);
  kit.finish()
}
