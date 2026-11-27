//! A wooden wheelbarrow: one wheel between two shafts, a box of boards, two legs.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Boards, Kit, ROUND_SIDES};
use crate::landmark::palette::{BOARD_BROWN, DARK_TIMBER, IRON, TIMBER};

use super::wheel::Wheel;

/// The barrow's wheel: 18 in across with six spokes and a nave as long as the gap
/// between the shafts. Old wooden barrows carry wheels of 16 to 20 in.
const WHEEL: Wheel = Wheel {
  radius: 0.23,
  nave: (0.05, 0.14),
  spokes: 6,
  spoke: (0.035, 0.025),
  felloe: (0.04, 0.045),
  tyre: 0.006,
};

/// How far south of the middle the wheel's axle is, in metres.
const WHEEL_AHEAD: f64 = 0.62;

/// How far north of the middle the handles end, in metres: with the wheel, a barrow
/// 1.6 m long.
const HANDLES_BACK: f64 = 0.85;

/// Half the gap between the shafts at the wheel and at the handles, in metres: the
/// handles 0.6 m apart, a hand's hang from each shoulder.
const SHAFT_ASIDE: (f64, f64) = (0.1, 0.3);

/// Height of the handles' ends with the barrow set down, in metres: where the hands
/// of someone stooping a little find them.
const HANDLE_HEIGHT: f64 = 0.55;

/// Width and depth of a shaft, in metres.
const SHAFT: (f64, f64) = (0.045, 0.06);

/// The box: width, length and the height of its boards, in metres: about 2.5 cubic
/// feet, a load of earth a man can wheel.
const BOX: (f64, f64, f64) = (0.56, 0.72, 0.24);

/// How far north of the middle the box's middle lies along the shafts, in metres.
const BOX_BACK: f64 = 0.05;

/// Thickness of the box's boards, in metres.
const BOARD: f64 = 0.02;

/// Side of a leg, in metres, and how far north of the middle the legs stand.
const LEG: (f64, f64) = (0.045, 0.42);

/// Seed of the boards' weathering. Any fixed number serves.
const SEED: u32 = 7_203;

/// Builds the wheelbarrow, its wheel to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let timber = Paint::new(TIMBER, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let boards = Paint::new(BOARD_BROWN, Surface::Wood);
  let run = WHEEL_AHEAD + HANDLES_BACK;
  let slope = (HANDLE_HEIGHT - WHEEL.radius).atan2(run);
  // Height of the shafts' middle line and half the gap between them, `north` metres
  // north of the middle.
  let shaft_at = |north: f64| {
    let share = (WHEEL_AHEAD + north) / run;

    (
      WHEEL.radius + (HANDLE_HEIGHT - WHEEL.radius) * share,
      SHAFT_ASIDE.0 + (SHAFT_ASIDE.1 - SHAFT_ASIDE.0) * share,
    )
  };

  kit.collide(Collider::rect(
    0.0,
    (WHEEL_AHEAD - HANDLES_BACK) / 2.0,
    BOX.0 / 2.0,
    run / 2.0,
    HANDLE_HEIGHT,
  ));
  kit.within(Wheel::on_axle(
    Vec3::new(0.0, WHEEL.radius, WHEEL_AHEAD),
    1.0,
  ));
  WHEEL.add(&mut kit, &timber);
  kit.outside();

  for side in [-1.0, 1.0] {
    kit.beam(
      Vec3::new(side * SHAFT_ASIDE.0, WHEEL.radius, WHEEL_AHEAD + SHAFT.1),
      Vec3::new(side * SHAFT_ASIDE.1, HANDLE_HEIGHT, -HANDLES_BACK),
      SHAFT.0,
      SHAFT.1,
      &dark,
    );

    let (height, aside) = shaft_at(LEG.1);

    if !kit.is_horizon() {
      kit.timber_at(
        [LEG.0, height, LEG.0],
        Vec3::new(side * aside, 0.0, -LEG.1),
        &dark,
      );
    }
  }

  if kit.is_horizon() {
    let (height, _) = shaft_at(BOX_BACK);

    kit.within(
      Frame::IDENTITY
        .turned_about(Vec3::X, -slope)
        .moved(Vec3::new(0.0, height + SHAFT.1 / 2.0, -BOX_BACK)),
    );
    kit.boxed([BOX.0, BOX.2 + BOARD, BOX.1], Vec3::ZERO, &boards);
    kit.outside();

    return kit.finish();
  }

  kit.rod(
    (
      Vec3::new(-SHAFT_ASIDE.0 - SHAFT.0, WHEEL.radius, WHEEL_AHEAD),
      WHEEL.tyre * 2.0,
    ),
    (
      Vec3::new(SHAFT_ASIDE.0 + SHAFT.0, WHEEL.radius, WHEEL_AHEAD),
      WHEEL.tyre * 2.0,
    ),
    ROUND_SIDES,
    &Paint::new(IRON, Surface::Metal),
  );

  // The box lies on the shafts, tipped back with them.
  let (height, _) = shaft_at(BOX_BACK);
  let (width, length, tall) = BOX;

  kit.within(
    Frame::IDENTITY
      .turned_about(Vec3::X, -slope)
      .moved(Vec3::new(0.0, height + SHAFT.1 / 2.0, -BOX_BACK)),
  );
  kit.boards(
    &Boards {
      width,
      length,
      thickness: BOARD,
      board: width / 3.0,
      gap: 0.004,
    },
    &Frame::IDENTITY,
    &timber,
    SEED,
  );

  for side in [-1.0, 1.0] {
    kit.timber_at(
      [BOARD, tall, length],
      Vec3::new(side * (width / 2.0 - BOARD / 2.0), BOARD, 0.0),
      &boards,
    );
  }

  kit.timber_at(
    [width - 2.0 * BOARD, tall, BOARD],
    Vec3::new(0.0, BOARD, length / 2.0 - BOARD / 2.0),
    &boards,
  );
  kit.timber_at(
    [width - 2.0 * BOARD, tall * 0.6, BOARD],
    Vec3::new(0.0, BOARD, -length / 2.0 + BOARD / 2.0),
    &boards,
  );
  kit.outside();
  kit.finish()
}
