//! A two-wheeled hand cart: a flat bed with low sides, pushed by two handles and stood
//! level on two legs.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Boards, Kit, ROUND_SIDES};
use crate::landmark::palette::{BOARD_BROWN, DARK_TIMBER, IRON, TIMBER};
use crate::landmark::sack::sack;

use super::wheel::Wheel;

/// The hand cart's wheels: 3 ft across, light, with ten spokes. A porter's or
/// costermonger's cart runs on wheels of 2 ft 6 in to 3 ft 6 in, large enough to
/// climb a kerb when the handles are pressed down.
const WHEEL: Wheel = Wheel {
  radius: 0.45,
  nave: (0.07, 0.2),
  spokes: 10,
  spoke: (0.04, 0.028),
  felloe: (0.055, 0.045),
  tyre: 0.008,
};

/// How far each side of the middle the wheels stand, in metres: outside a bed 0.8 m
/// wide, the whole narrow enough for a 4 ft doorway or a market alley.
const TRACK: f64 = 0.55;

/// Width and length of the bed, in metres.
const BED: (f64, f64) = (0.8, 1.3);

/// The bed's boards: thickness, the most one is wide and the gap, in metres.
const FLOOR: (f64, f64, f64) = (0.025, 0.2, 0.006);

/// Width and depth of the two long timbers that are frame and handles in one, in
/// metres, and how far each side of the middle they lie.
const RAIL: (f64, f64, f64) = (0.05, 0.065, 0.33);

/// How far the handles run past the bed to the north, in metres: a pace, so the
/// pusher's shins clear the legs.
const HANDLE: f64 = 0.75;

/// Height of the low boards round the bed, and their thickness, in metres.
const SIDE: (f64, f64) = (0.18, 0.022);

/// Side of the two legs, in metres, and how far north of the axle they stand.
const LEG: (f64, f64) = (0.05, 0.55);

/// Radius of the iron axle, in metres.
const AXLE: f64 = 0.018;

/// Seed of the boards' weathering. Any fixed number serves.
const SEED: u32 = 7_202;

/// Builds the hand cart, its handles to the north.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let timber = Paint::new(TIMBER, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let boards = Paint::new(BOARD_BROWN, Surface::Wood);
  let (width, length) = BED;
  let rail_foot = WHEEL.radius + AXLE;
  let floor = rail_foot + RAIL.1;
  let top = floor + FLOOR.0;
  let reach = TRACK + WHEEL.nave.1 / 2.0;

  kit.collide(Collider::rect(
    0.0,
    -HANDLE / 2.0,
    reach,
    (length + HANDLE) / 2.0,
    top + SIDE.0,
  ));

  for side in [-1.0, 1.0] {
    kit.within(Wheel::on_axle(
      Vec3::new(side * TRACK, WHEEL.radius, 0.0),
      side,
    ));
    WHEEL.add(&mut kit, &timber);
  }

  kit.outside();

  if kit.is_horizon() {
    kit.boxed(
      [width, top + SIDE.0 - rail_foot, length],
      Vec3::Y * rail_foot,
      &boards,
    );

    return kit.finish();
  }

  kit.rod(
    (Vec3::new(-reach, WHEEL.radius, 0.0), AXLE),
    (Vec3::new(reach, WHEEL.radius, 0.0), AXLE),
    ROUND_SIDES,
    &Paint::new(IRON, Surface::Metal),
  );

  for side in [-1.0, 1.0] {
    kit.timber_at(
      [RAIL.0, RAIL.1, length + HANDLE],
      Vec3::new(side * RAIL.2, rail_foot, -HANDLE / 2.0),
      &dark,
    );
    kit.timber_at(
      [LEG.0, rail_foot, LEG.0],
      Vec3::new(side * RAIL.2, 0.0, -LEG.1),
      &dark,
    );
    kit.timber_at(
      [SIDE.1, SIDE.0, length],
      Vec3::new(side * (width / 2.0 - SIDE.1 / 2.0), top, 0.0),
      &boards,
    );
  }

  // The bar the two handles are joined by, and the brace between the legs.
  kit.rod(
    (
      Vec3::new(
        -RAIL.2,
        rail_foot + RAIL.1 / 2.0,
        -length / 2.0 - HANDLE + RAIL.0,
      ),
      RAIL.0 / 2.0,
    ),
    (
      Vec3::new(
        RAIL.2,
        rail_foot + RAIL.1 / 2.0,
        -length / 2.0 - HANDLE + RAIL.0,
      ),
      RAIL.0 / 2.0,
    ),
    ROUND_SIDES,
    &timber,
  );
  kit.timber_at(
    [RAIL.2 * 2.0, LEG.0, LEG.0 / 2.0],
    Vec3::new(0.0, rail_foot / 2.0, -LEG.1),
    &dark,
  );
  kit.boards(
    &Boards {
      width,
      length,
      thickness: FLOOR.0,
      board: FLOOR.1,
      gap: FLOOR.2,
    },
    &Frame::at(Vec3::Y * floor),
    &timber,
    SEED,
  );

  for end in [-1.0, 1.0] {
    kit.timber_at(
      [width - 2.0 * SIDE.1, SIDE.0, SIDE.1],
      Vec3::new(0.0, top, end * (length / 2.0 - SIDE.1 / 2.0)),
      &boards,
    );
  }

  sack(&mut kit, &Frame::at(Vec3::new(0.12, top, 0.3)), 0.9, 1.0);
  kit.finish()
}
