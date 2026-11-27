//! A stone boundary wall with a coping, laid in courses.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::prism;

use crate::landmark::kit::{Coursing, Kit};
use crate::landmark::palette::{FIELD_STONE, GREY_STONE, STONE_MOTTLE};

/// Height of the wall under its coping, in metres. A field or churchyard wall stands
/// 4 ft to 4 ft 6 in to the coping: high enough to turn a sheep, low enough to see
/// over.
const HEIGHT: f64 = 1.2;

/// Thickness of the wall at its foot and under the coping, in metres: it is built
/// with a batter of about one in ten each side, as dry-stone and rubble walls are.
const THICKNESS: (f64, f64) = (0.6, 0.42);

/// Height of a course and length of a stone, about, in metres.
const STONE: (f64, f64) = (0.17, 0.36);

/// The coping: its height, how far it overhangs each side, and the length of a
/// coping stone, in metres.
const COPING: (f64, f64, f64) = (0.12, 0.04, 0.5);

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 7_301;

/// Builds a wall `length` metres long, running along x.
pub(super) fn build(length: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(FIELD_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let cope = Paint::new(GREY_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let length = length.max(STONE.1);

  kit.collide(Collider::rect(
    0.0,
    0.0,
    length / 2.0,
    THICKNESS.0 / 2.0,
    HEIGHT + COPING.0,
  ));

  if kit.is_horizon() {
    let (foot, top, tall) = (
      THICKNESS.0 / 2.0,
      THICKNESS.1 / 2.0 + COPING.1,
      HEIGHT + COPING.0,
    );

    kit.add(
      &prism(
        &[(-foot, 0.0), (foot, 0.0), (top, tall), (-top, tall)],
        Vec3::X * (-length / 2.0),
        Vec3::X * (length / 2.0),
        Vec3::Y,
      ),
      &stone,
      Shading::Flat,
    );

    return kit.finish();
  }

  // The run is laid out from 0 at full thickness and drawn in toward the top.
  let batter = move |point: Vec3| {
    let narrowing = 1.0 - (1.0 - THICKNESS.1 / THICKNESS.0) * (point.y / HEIGHT).clamp(0.0, 1.0);

    Vec3::new(point.x - length / 2.0, point.y, point.z * narrowing)
  };

  kit.coursed(
    &Coursing {
      length,
      base: 0.0,
      height: HEIGHT,
      thickness: THICKNESS.0,
      course: STONE.0,
      stone: STONE.1,
      loops: false,
      segments: 1,
    },
    batter,
    &stone,
    SEED,
  );
  kit.coursed(
    &Coursing {
      length,
      base: HEIGHT,
      height: COPING.0,
      thickness: THICKNESS.1 + 2.0 * COPING.1,
      course: COPING.0,
      stone: COPING.2,
      loops: false,
      segments: 1,
    },
    move |point| Vec3::new(point.x - length / 2.0, point.y, point.z),
    &cope,
    SEED + 1,
  );
  kit.finish()
}
