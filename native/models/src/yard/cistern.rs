//! A cistern: a round stone tank of rainwater, half covered with boards, with a
//! dipping bucket on its rim.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::cylinder;

use crate::landmark::kit::{Boards, Coursing, Kit, ROUND_SIDES};
use crate::landmark::palette::{BOARD_BROWN, GREY_STONE, STONE_MOTTLE, TIMBER, WATER};

/// Outside radius of the cistern, its wall's thickness and its height above ground,
/// in metres. A castle's yard cistern holding a few thousand gallons is 3 to 4 m
/// across; its kerb stands waist high so nothing falls in.
const TANK: (f64, f64, f64) = (1.75, 0.35, 1.0);

/// The coping: its height and how far it overhangs each side, in metres.
const COPING: (f64, f64) = (0.12, 0.04);

/// How far below the rim the water stands, in metres.
const WATER_DOWN: f64 = 0.3;

/// Thickness of the cover's boards, in metres.
const COVER: f64 = 0.035;

/// How many sides the tank has up close.
const SIDES: usize = 40;

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 7_902;

/// Builds the cistern.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let (outer, wall, tall) = TANK;
  let middle = outer - wall / 2.0;
  let sides = kit.sides(SIDES);

  kit.collide(Collider::round(0.0, 0.0, outer, tall));

  if kit.is_horizon() {
    kit.add(&cylinder(outer, tall, sides), &stone, Shading::Soft);

    return kit.finish();
  }

  let ring = |base: f64, height: f64, spread: f64, length: f64| Coursing {
    length: TAU * middle,
    base,
    height,
    thickness: wall + 2.0 * spread,
    course: 0.22_f64.min(height),
    stone: length,
    loops: true,
    segments: SIDES,
  };

  kit.coursed(
    &ring(0.0, tall - COPING.0, 0.0, 0.42),
    Coursing::round(middle),
    &stone,
    SEED,
  );
  kit.coursed(
    &ring(tall - COPING.0, COPING.0, COPING.1, 0.6),
    Coursing::round(middle),
    &stone,
    SEED + 1,
  );
  kit.add(
    &cylinder(outer - wall, tall - WATER_DOWN, sides),
    &Paint::new(WATER, Surface::Water),
    Shading::Soft,
  );

  // Half the tank is covered: boards laid across on the rim, to keep leaves out.
  kit.boards(
    &Boards {
      width: outer * 0.95,
      length: outer * 1.9,
      thickness: COVER,
      board: 0.22,
      gap: 0.01,
    },
    &Frame::at(Vec3::new(-outer * 0.5, tall, 0.0)),
    &Paint::new(BOARD_BROWN, Surface::Wood),
    SEED + 2,
  );

  if kit.is_close() {
    kit.drum(
      (0.12, 0.15),
      0.28,
      Vec3::new(middle * 0.7, tall, middle * 0.7),
      ROUND_SIDES,
      &Paint::new(TIMBER, Surface::Wood),
    );
  }

  kit.finish()
}
