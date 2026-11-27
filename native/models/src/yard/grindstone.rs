//! A grindstone: a sandstone wheel in a timber frame, turned by a crank over a water
//! trough.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::cylinder;

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, IRON, POST_BROWN};

/// Radius and thickness of the stone, in metres: a 2 ft wheel 4 in thick, for
/// scythes and axes.
const STONE: (f64, f64) = (0.3, 0.1);

/// Colour of the stone: buff sandstone.
const SANDSTONE: [u8; 3] = [0xb4, 0xa4, 0x84];

/// Height of the stone's axle, in metres: so the rim is at the height of the
/// grinder's hands when he sits or stoops.
const AXLE: f64 = 0.75;

/// Length and width of the frame, in metres.
const FRAME: (f64, f64) = (1.1, 0.42);

/// Side of the frame's timbers, in metres.
const TIMBER: f64 = 0.07;

/// The crank: its arm and its handle, in metres.
const CRANK: (f64, f64) = (0.2, 0.15);

/// How many sides the stone has up close.
const SIDES: usize = 28;

/// Builds the grindstone, the stone's axle along z, its crank to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let leg = Paint::new(POST_BROWN, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let iron = Paint::new(IRON, Surface::Metal);
  let (long, wide) = FRAME;
  let rail = AXLE - TIMBER / 2.0;

  kit.collide(Collider::rect(
    0.0,
    0.0,
    long / 2.0,
    wide / 2.0,
    AXLE + STONE.0,
  ));
  // The stone stands on edge: a disc turned to lie along z.
  kit.within(crate::math::Frame {
    x: Vec3::X,
    y: Vec3::Z,
    z: -Vec3::Y,
    origin: Vec3::new(0.0, AXLE, -STONE.1 / 2.0),
  });
  kit.add(
    &cylinder(STONE.0, STONE.1, kit.sides(SIDES)),
    &Paint::new(SANDSTONE, Surface::Stone).mottled(0.08),
    Shading::Soft,
  );
  kit.outside();

  if kit.is_horizon() {
    // The frame as one block under the stone.
    kit.boxed([long, rail, wide], Vec3::ZERO, &dark);

    return kit.finish();
  }

  for side in [-1.0, 1.0] {
    let z = side * (wide / 2.0 - TIMBER / 2.0);

    kit.timber_at(
      [long, TIMBER, TIMBER],
      Vec3::new(0.0, rail - TIMBER / 2.0, z),
      &dark,
    );

    for end in [-1.0, 1.0] {
      kit.beam(
        Vec3::new(end * (long / 2.0), 0.0, z * 1.3),
        Vec3::new(end * (long / 2.0 - 0.15), rail, z),
        TIMBER,
        TIMBER,
        &leg,
      );
    }
  }

  // The trough the stone's foot runs in, and the crank.
  kit.timber_at(
    [STONE.0 * 2.4, 0.16, wide - 2.0 * TIMBER],
    Vec3::Y * (AXLE - STONE.0 - 0.1),
    &dark,
  );

  let end = Vec3::new(0.0, AXLE, wide / 2.0 + 0.05);

  kit.rod(
    (Vec3::new(0.0, AXLE, -wide / 2.0), 0.018),
    (end, 0.018),
    ROUND_SIDES,
    &iron,
  );
  kit.rod(
    (end, 0.012),
    (end + Vec3::new(CRANK.0, -0.05, 0.0), 0.012),
    THIN_SIDES,
    &iron,
  );
  kit.rod(
    (end + Vec3::new(CRANK.0, -0.05, 0.0), 0.018),
    (end + Vec3::new(CRANK.0, -0.05, CRANK.1), 0.018),
    THIN_SIDES,
    &leg,
  );
  kit.finish()
}
