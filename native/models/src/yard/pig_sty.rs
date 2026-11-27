//! A pig sty: a low stone house with a lean-to roof and a walled yard before it, with
//! a trough.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Coursing, Kit, Pitch};
use crate::landmark::palette::{FIELD_STONE, GREY_STONE, SHINGLE, STONE_MOTTLE};

use super::trough::{PICKED, water};

/// Width of the sty and the depths of its house and of its yard, in metres: 9 ft by
/// 6 ft of house and as much yard, for a sow and her litter.
const PLAN: (f64, f64, f64) = (2.8, 1.8, 2.0);

/// Thickness of the walls, in metres.
const WALL: f64 = 0.35;

/// Height of the yard's wall, in metres: 3 ft 6 in, which a pig cannot get its
/// trotters over.
const YARD_WALL: f64 = 1.05;

/// Height of the house's walls at the front and at the back, in metres: the roof
/// falls to the back.
const HOUSE_WALL: (f64, f64) = (1.6, 1.25);

/// Width of the gap in the yard wall for the gate, in metres.
const GATEWAY: f64 = 0.7;

/// One slate of the roof: width, length and thickness, in metres.
const SLATES: (f64, f64, f64) = (0.25, 0.4, 0.02);

/// The trough in the yard.
const TROUGH: crate::landmark::kit::Basin = crate::landmark::kit::Basin {
  size: [1.0, 0.25, 0.4],
  wall: 0.07,
  floor: 0.08,
  corner: 0.08,
  rough: PICKED,
};

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 8_002;

/// Builds the sty: the house to the north, the yard and its gateway to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(FIELD_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let (wide, house, yard) = PLAN;
  let depth = house + yard;
  let (north, south) = (-depth / 2.0, depth / 2.0);
  let mid = north + house;
  // One straight wall from (x0, z0) to (x1, z1), `tall` high.
  let wall = |kit: &mut Kit, from: (f64, f64), to: (f64, f64), tall: f64, seed: u32| {
    let run = Vec3::new(to.0 - from.0, 0.0, to.1 - from.1);
    let length = run.length();
    let along = run.unit_or(Vec3::X);
    let across = Vec3::Y.cross(along) * -1.0;
    let middle = Vec3::new((from.0 + to.0) / 2.0, 0.0, (from.1 + to.1) / 2.0);

    kit.collide(Collider {
      turn: along.x.atan2(along.z) - std::f64::consts::FRAC_PI_2,
      ..Collider::rect(middle.x, middle.z, length / 2.0, WALL / 2.0, tall)
    });

    if kit.is_horizon() {
      return;
    }

    kit.coursed(
      &Coursing {
        length,
        base: 0.0,
        height: tall,
        thickness: WALL,
        course: 0.19,
        stone: 0.38,
        loops: false,
        segments: 1,
      },
      move |point| Vec3::new(from.0, point.y, from.1) + along * point.x + across * point.z,
      &stone,
      seed,
    );
  };
  let inset = wide / 2.0 - WALL / 2.0;

  if kit.is_horizon() {
    // The house as one block and the yard's three walls.
    kit.boxed(
      [wide, HOUSE_WALL.1, house],
      Vec3::Z * (north + house / 2.0),
      &stone,
    );
    kit.boxed(
      [wide, YARD_WALL, WALL],
      Vec3::Z * (south - WALL / 2.0),
      &stone,
    );

    for side in [-1.0, 1.0] {
      kit.boxed(
        [WALL, YARD_WALL, yard],
        Vec3::new(side * inset, 0.0, mid + yard / 2.0),
        &stone,
      );
    }
  }

  // The house: back, two sides (as high as the front) and a front with a doorway.
  wall(
    &mut kit,
    (-wide / 2.0, north + WALL / 2.0),
    (wide / 2.0, north + WALL / 2.0),
    HOUSE_WALL.1,
    SEED,
  );

  for (number, side) in [(1, -1.0), (2, 1.0)] {
    wall(
      &mut kit,
      (side * inset, north + WALL),
      (side * inset, mid),
      HOUSE_WALL.1,
      SEED + number,
    );
    wall(
      &mut kit,
      (side * inset, mid),
      (side * inset, south - WALL),
      YARD_WALL,
      SEED + 2 + number,
    );
  }

  wall(
    &mut kit,
    (-wide / 2.0 + WALL, mid),
    (-0.4, mid),
    HOUSE_WALL.0,
    SEED + 5,
  );
  wall(
    &mut kit,
    (0.4, mid),
    (wide / 2.0 - WALL, mid),
    HOUSE_WALL.0,
    SEED + 6,
  );
  // The yard's front wall, with the gateway at its east end.
  wall(
    &mut kit,
    (-wide / 2.0, south - WALL / 2.0),
    (wide / 2.0 - WALL - GATEWAY, south - WALL / 2.0),
    YARD_WALL,
    SEED + 7,
  );

  // The roof: one pitch falling from the front wall to the back.
  let fall = HOUSE_WALL.0 - HOUSE_WALL.1 + 0.12;
  let span = house + 0.3;
  let pitch = Pitch {
    along: wide + 0.3,
    slope: span.hypot(fall),
    steep: fall.atan2(span),
    shingle: SLATES,
  };

  kit.shingled(
    &pitch,
    &pitch.falling(Vec3::new(0.0, HOUSE_WALL.0 + 0.14, mid + 0.15), -1.0),
    &Paint::new(SHINGLE, Surface::Tile),
    SEED + 8,
  );

  if !kit.is_horizon() {
    let at = Vec3::new(-wide / 2.0 + WALL + 0.6, 0.0, south - WALL - 0.3);
    let grey = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);

    kit.basin(&TROUGH, at, &grey, SEED + 9);
    water(&mut kit, &TROUGH, at);
  }

  kit.finish()
}
