//! A hen coop: a small boarded ark with a shingled roof, a pop-hole and a ramp.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::prism;

use crate::landmark::kit::{Kit, Pitch};
use crate::landmark::palette::{BOARD_BROWN, DARK_TIMBER, SHINGLE};

/// Length, width and wall height of the coop, in metres: roosting for a dozen hens
/// at a foot of perch each.
const HOUSE: (f64, f64, f64) = (1.6, 1.0, 0.6);

/// Height of the coop's floor above the ground, in metres: on legs, out of reach of
/// rats and damp.
const RAISED: f64 = 0.35;

/// Rise of the roof, in metres, and how far it overhangs all round.
const ROOF: (f64, f64) = (0.4, 0.1);

/// One shingle of the roof: width, length and thickness, in metres.
const SHINGLES: (f64, f64, f64) = (0.11, 0.26, 0.012);

/// Width and height of the pop-hole, in metres: a hen is 8 in wide and 12 high.
const POP_HOLE: (f64, f64) = (0.25, 0.32);

/// Length of the ramp, in metres, and its width.
const RAMP: (f64, f64) = (0.9, 0.22);

/// Side of the legs, in metres.
const LEG: f64 = 0.07;

/// Colour seen in the pop-hole: darkness.
const HOLE: [u8; 3] = [0x1a, 0x14, 0x0c];

/// Seed of the shingles. Any fixed number serves.
const SEED: u32 = 8_001;

/// Builds the coop, its pop-hole and ramp to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let boards = Paint::new(BOARD_BROWN, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let (long, wide, tall) = HOUSE;
  let eaves = RAISED + tall;

  kit.collide(Collider::rect(0.0, 0.0, long / 2.0, wide / 2.0, eaves));
  kit.timber_at([long, tall, wide], Vec3::Y * RAISED, &boards);
  // The gables: the house's end walls carried up to the ridge, which runs along x.
  kit.add(
    &prism(
      &[
        (-wide / 2.0, eaves),
        (wide / 2.0, eaves),
        (0.0, eaves + ROOF.0),
      ],
      Vec3::X * (-long / 2.0),
      Vec3::X * (long / 2.0),
      Vec3::Y,
    ),
    &boards,
    Shading::Flat,
  );

  let span = wide / 2.0 + ROOF.1;
  let rise = ROOF.0 * span / (wide / 2.0);
  let pitch = Pitch {
    along: long + 2.0 * ROOF.1,
    slope: span.hypot(rise),
    steep: rise.atan2(span),
    shingle: SHINGLES,
  };

  for side in [-1.0, 1.0] {
    kit.shingled(
      &pitch,
      &pitch.falling(Vec3::Y * (eaves + ROOF.0 + 0.02), side),
      &Paint::new(SHINGLE, Surface::Wood),
      SEED,
    );
  }

  for (east, south) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
    if kit.is_horizon() {
      break;
    }

    kit.timber_at(
      [LEG, RAISED, LEG],
      Vec3::new(east * (long / 2.0 - LEG), 0.0, south * (wide / 2.0 - LEG)),
      &dark,
    );
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  kit.boxed(
    [POP_HOLE.0, POP_HOLE.1, 0.02],
    Vec3::new(-long / 4.0, RAISED + 0.02, wide / 2.0),
    &Paint::new(HOLE, Surface::Plain),
  );

  // The ramp: a board with cleats, from the pop-hole down to the ground.
  let run = (RAMP.0 * RAMP.0 - RAISED * RAISED).max(0.0).sqrt();
  let frame = Frame::IDENTITY
    .moved(Vec3::Z * (RAMP.0 / 2.0))
    .turned_about(Vec3::X, RAISED.atan2(run))
    .moved(Vec3::new(-long / 4.0, RAISED, wide / 2.0));

  kit.timber([RAMP.1, 0.02, RAMP.0], &frame, &boards);

  if kit.is_near() {
    for cleat in 1..6 {
      kit.timber(
        [RAMP.1, 0.015, 0.02],
        &Frame::at(Vec3::new(
          0.0,
          0.02,
          RAMP.0 * (f64::from(cleat) / 6.0 - 0.5),
        ))
        .then(&frame),
        &dark,
      );
    }
  }

  kit.finish()
}
