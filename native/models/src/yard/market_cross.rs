//! A market cross: a carved stone shaft and cross-head on a flight of round steps.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{cylinder, frustum, lathe};

use crate::landmark::kit::{Coursing, Kit};
use crate::landmark::palette::{DAIS_STONE, GREY_STONE, PALE_STONE, STONE_MOTTLE};

/// The steps: how many, the rise of each and the going of each, in metres. A calvary
/// of four steps a foot wide and 8 in high, to sit and to stand goods on.
const STEPS: (usize, f64, f64) = (4, 0.2, 0.34);

/// Radius of the top step, in metres.
const TOP_STEP: f64 = 0.75;

/// The socket stone the shaft is leaded into: its side and height, in metres.
const SOCKET: (f64, f64) = (0.7, 0.5);

/// The shaft: its half-width at the foot and under the head, and its height, in
/// metres: 11 ft, eight-sided.
const SHAFT: (f64, f64, f64) = (0.15, 0.11, 3.4);

/// The cross-head: how far its arms reach from the middle, and half the width of an
/// arm, in metres.
const HEAD: (f64, f64) = (0.42, 0.09);

/// How the stone is dressed: tool marks 6 cm apart and 4 mm deep.
const DRESSED: (f64, f64) = (0.06, 0.004);

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 7_805;

/// Builds the cross.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(DAIS_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let fine = Paint::new(PALE_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let (steps, rise, going) = STEPS;
  let top = rise * real(steps);

  kit.collide(Collider::round(0.0, 0.0, TOP_STEP, top));

  for step in 0..steps {
    let outer = TOP_STEP + going * real(steps - 1 - step);
    let base = rise * real(step);

    if kit.is_horizon() {
      if step == 0 {
        kit.add(&frustum(outer, TOP_STEP, top, 6), &stone, Shading::Soft);
      }

      continue;
    }

    // Each step is a ring of stones round the body of the one above.
    let middle = outer - going / 2.0;

    kit.coursed(
      &Coursing {
        length: TAU * middle,
        base,
        height: rise,
        thickness: going,
        course: rise,
        stone: 0.55,
        loops: true,
        segments: 32,
      },
      Coursing::round(middle),
      &stone,
      SEED + u32::try_from(step).unwrap_or(0),
    );
    kit.add(
      &cylinder(outer - going + 0.03, rise - 0.004, kit.sides(32)).moved(Vec3::Y * base),
      &stone.toned(0.9),
      Shading::Soft,
    );
  }

  if kit.is_horizon() {
    // The shaft and the head as two bars; the socket is inside the steps' stand-in.
    let foot = top + SOCKET.1;

    kit.boxed(
      [SHAFT.0 * 2.0, SHAFT.2 + HEAD.0 * 2.0, SHAFT.0 * 2.0],
      Vec3::Y * top,
      &fine,
    );
    kit.boxed(
      [HEAD.0 * 2.0, HEAD.1 * 2.0, HEAD.1 * 1.6],
      Vec3::Y * (foot + SHAFT.2 + HEAD.0 - HEAD.1),
      &fine,
    );

    return kit.finish();
  }

  let grey = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);

  kit.hewn_at(
    [SOCKET.0, SOCKET.1, SOCKET.0],
    Vec3::Y * top,
    DRESSED,
    &grey,
    SEED + 9,
  );

  // The shaft, eight-sided, with a moulded collar under the head.
  let foot = top + SOCKET.1;
  let (wide, narrow, tall) = SHAFT;
  let profile = [
    (wide * 1.25, 0.0),
    (wide * 1.25, 0.08),
    (wide, 0.16),
    (narrow, tall - 0.3),
    (narrow * 1.5, tall - 0.24),
    (narrow * 1.5, tall - 0.16),
    (narrow * 1.1, tall - 0.1),
    (narrow * 1.1, tall),
  ];

  kit.add(
    &lathe(&profile, 8).moved(Vec3::Y * foot),
    &fine,
    Shading::Flat,
  );

  // The head: an upright and two arms, their ends splayed.
  let middle = foot + tall + HEAD.0;
  let (reach, half) = HEAD;

  kit.hewn_at(
    [half * 2.0, reach * 2.0, half * 1.6],
    Vec3::Y * (foot + tall),
    DRESSED,
    &fine,
    SEED + 10,
  );
  kit.hewn_at(
    [reach * 2.0, half * 2.0, half * 1.6],
    Vec3::Y * (middle - half),
    DRESSED,
    &fine,
    SEED + 11,
  );
  kit.finish()
}
