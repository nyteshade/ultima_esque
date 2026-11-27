//! A village pump: an oak-cased pump with a lead spout and an iron handle, over a
//! stone sink.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Basin, Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, GREY_STONE, IRON, STONE_MOTTLE, WATER};

/// Side and height of the pump's wooden case, in metres: boards round a bored elm
/// barrel, shoulder high so the handle is worked at the waist.
const CASE: (f64, f64) = (0.3, 1.55);

/// Side and height of the cap on the case, in metres.
const CAP: (f64, f64) = (0.38, 0.08);

/// Height of the spout, in metres, and how far it stands out: a bucket stands under
/// it on the sink's rim.
const SPOUT: (f64, f64) = (0.85, 0.3);

/// Colour of the lead spout.
const LEAD: [u8; 3] = [0x6e, 0x72, 0x78];

/// The handle: height of its pivot, its length behind the pump, and how far its grip
/// hangs down, in metres.
const HANDLE: (f64, f64, f64) = (1.3, 0.75, 0.45);

/// The stone sink under the spout.
const SINK: Basin = Basin {
  size: [0.8, 0.3, 0.6],
  wall: 0.08,
  floor: 0.1,
  corner: 0.09,
  rough: (0.06, 0.006),
};

/// The slab the pump stands on: its size (x, y, z) in metres.
const SLAB: [f64; 3] = [1.3, 0.1, 1.9];

/// Seed of the stone's tooling. Any fixed number serves.
const SEED: u32 = 7_901;

/// Builds the pump, its spout to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let oak = Paint::new(DARK_TIMBER, Surface::Wood);
  let iron = Paint::new(IRON, Surface::Metal);
  let at = Vec3::new(0.0, SLAB[1], -0.3);
  let sink = Vec3::new(
    0.0,
    SLAB[1],
    at.z + CASE.0 / 2.0 + SINK.size[2] / 2.0 + 0.02,
  );

  kit.collide(Collider::rect(
    0.0,
    at.z,
    CASE.0 / 2.0,
    CASE.0 / 2.0,
    CASE.1,
  ));
  kit.collide(Collider::rect(
    0.0,
    sink.z,
    SINK.size[0] / 2.0,
    SINK.size[2] / 2.0,
    SINK.size[1],
  ));
  kit.hewn_at(SLAB, Vec3::ZERO, SINK.rough, &stone, SEED);
  kit.timber_at([CASE.0, CASE.1, CASE.0], at, &oak);
  kit.basin(&SINK, sink, &stone, SEED + 1);

  if kit.is_horizon() {
    return kit.finish();
  }

  kit.timber_at([CAP.0, CAP.1, CAP.0], at + Vec3::Y * CASE.1, &oak);

  let mouth = at + Vec3::new(0.0, SPOUT.0, CASE.0 / 2.0);

  kit.rod(
    (mouth, 0.035),
    (mouth + Vec3::new(0.0, -0.05, SPOUT.1), 0.03),
    ROUND_SIDES,
    &Paint::new(LEAD, Surface::Metal),
  );

  // The handle: a lever through the case, its long arm curving down behind.
  let pivot = at + Vec3::Y * HANDLE.0;
  let elbow = pivot + Vec3::new(0.0, 0.12, -HANDLE.1 * 0.6);
  let grip = pivot + Vec3::new(0.0, -HANDLE.2, -HANDLE.1);

  kit.rod(
    (pivot + Vec3::Z * 0.1, 0.014),
    (elbow, 0.014),
    THIN_SIDES,
    &iron,
  );
  kit.rod((elbow, 0.014), (grip, 0.018), THIN_SIDES, &iron);

  if kit.is_close() {
    kit.boxed(
      [
        SINK.size[0] - 2.0 * SINK.wall,
        SINK.size[1] - SINK.floor - 0.05,
        SINK.size[2] - 2.0 * SINK.wall,
      ],
      sink + Vec3::Y * SINK.floor,
      &Paint::new(WATER, Surface::Water),
    );

    for height in [0.25, CASE.1 - 0.2] {
      // An iron band round the case.
      kit.boxed(
        [CASE.0 + 0.012, 0.04, CASE.0 + 0.012],
        at + Vec3::Y * height,
        &iron,
      );
    }
  }

  kit.finish()
}
