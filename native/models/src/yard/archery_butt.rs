//! An archery butt: a round boss of coiled straw on a timber stand, with a painted
//! face.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::cylinder;

use crate::landmark::kit::Kit;
use crate::landmark::palette::{LINEN, POST_BROWN, STRAW};

/// Radius and thickness of the boss, in metres: 4 ft across and 8 in of coiled
/// straw, which stops a war arrow.
const BOSS: (f64, f64) = (0.61, 0.2);

/// Height of the boss's middle, in metres: the gold is 4 ft 3 in from the ground.
const MIDDLE: f64 = 1.3;

/// How far the boss leans back from upright, in radians: 15°, so arrows strike it
/// square at the end of their fall.
const LEAN: f64 = 0.26;

/// The painted rings: radius as a share of the boss, and colour, from the outside in.
const RINGS: [(f64, [u8; 3]); 4] = [
  (0.92, [0xe6, 0xdf, 0xcf]),
  (0.7, [0x2a, 0x2a, 0x2c]),
  (0.45, [0x4a, 0x7a, 0xb0]),
  (0.2, [0xb8, 0x3a, 0x2a]),
];

/// Side of the stand's three legs, in metres, and how far out their feet stand.
const LEG: (f64, f64) = (0.07, 0.75);

/// How many sides the boss has up close.
const SIDES: usize = 32;

/// Builds the butt, its face to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let leg = Paint::new(POST_BROWN, Surface::Wood);
  let (radius, thick) = BOSS;
  let sides = kit.sides(SIDES);
  // The boss is built lying flat, face up, then stood leaning back.
  let frame = Frame::IDENTITY
    .turned_about(Vec3::X, std::f64::consts::FRAC_PI_2 - LEAN)
    .moved(Vec3::Y * MIDDLE);

  kit.collide(Collider::rect(
    0.0,
    -LEG.1 / 2.0,
    radius,
    LEG.1 * 0.8,
    MIDDLE + radius,
  ));
  kit.place(
    cylinder(radius, thick, sides).moved(Vec3::Y * (-thick / 2.0)),
    &frame,
    &Paint::new(STRAW, Surface::Thatch).mottled(0.08),
    Shading::Soft,
  );

  let top = Vec3::new(0.0, MIDDLE + radius * 0.8, -thick);

  for foot in [
    Vec3::new(-LEG.1, 0.0, 0.15),
    Vec3::new(LEG.1, 0.0, 0.15),
    Vec3::new(0.0, 0.0, -LEG.1 * 1.3),
  ] {
    kit.beam(foot, top, LEG.0, LEG.0, &leg);
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  if !kit.is_close() {
    kit.place(
      cylinder(radius * RINGS[0].0, 0.004, sides).moved(Vec3::Y * (thick / 2.0)),
      &frame,
      &Paint::new(LINEN, Surface::Cloth),
      Shading::Soft,
    );

    return kit.finish();
  }

  for (number, (share, color)) in RINGS.into_iter().enumerate() {
    kit.place(
      cylinder(radius * share, 0.004, sides)
        .moved(Vec3::Y * (thick / 2.0 + 0.004 * crate::number::real(number))),
      &frame,
      &Paint::new(color, Surface::Cloth),
      Shading::Soft,
    );
  }

  kit.finish()
}
