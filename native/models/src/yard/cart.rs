//! A two-wheeled farm cart, unhitched and tipped forward onto its shafts.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{Station, sweep};

use crate::landmark::kit::{Boards, Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{BOARD_BROWN, DARK_TIMBER, IRON, TIMBER};
use crate::landmark::sack::{lying, sack};

use super::wheel::Wheel;

/// The cart's wheels. A farm cart's are 4 ft 6 in to 5 ft across (1.4 m here), to ride
/// over ruts, with twelve spokes, two to each of six felloes; the nave is an elm
/// block about a foot across and a foot long, the felloes 3.5 in deep and 3 in wide
/// under a half-inch iron tyre.
const WHEEL: Wheel = Wheel {
  radius: 0.7,
  nave: (0.13, 0.3),
  spokes: 12,
  spoke: (0.075, 0.04),
  felloe: (0.09, 0.075),
  tyre: 0.012,
};

/// How far each side of the middle the wheels stand, in metres. Same value as in
/// `renderer/interiors/yard/cart.js`: a track of 1.9 m, as wide as the ruts of old
/// roads.
const TRACK: f64 = 0.95;

/// Side of the wooden axle bed, in metres.
const AXLE: f64 = 0.12;

/// Width and length of the cart's bed, in metres: 5 ft by 8 ft, a ton of dung or
/// thirty sheaves.
const BED: (f64, f64) = (1.5, 2.5);

/// How far behind the axle the bed's middle is, in metres: none, so the load balances.
const BED_BACK: f64 = 0.0;

/// The bed's floor boards: thickness, the most one is wide and the gap, in metres.
const FLOOR: (f64, f64, f64) = (0.03, 0.22, 0.008);

/// Width and depth of the two long timbers the body is framed on, in metres, and how
/// far each side of the middle they lie.
const SOLE: (f64, f64, f64) = (0.09, 0.11, 0.6);

/// Side of the cross bearers under the floor, in metres, and how many there are.
const BEARER: (f64, usize) = (0.07, 4);

/// Height of the cart's sides above the bed, in metres. Same value as in cart.js.
const SIDE: f64 = 0.5;

/// The side boards: thickness, the most one is wide and the gap, in metres.
const BOARD: (f64, f64, f64) = (0.025, 0.17, 0.01);

/// Side of the stakes that hold the side boards, in metres, and how many hold each.
const STAKE: (f64, usize) = (0.06, 4);

/// Length of the shafts beyond the bed, in metres. Same value as in cart.js: a cart
/// horse is about 2.4 m long and stands with its quarters just clear of the body.
const SHAFT: f64 = 2.0;

/// How far each side of the middle the shafts' tips are, in metres: 0.9 m between
/// them, a cart horse's girth and room to spare.
const SHAFT_TIP_ASIDE: f64 = 0.45;

/// How much thinner a shaft is at its tip than at the body, as a share.
const SHAFT_TAPER: f64 = 0.7;

/// Height of the middle of the shafts' tips where they rest on the ground, in metres.
const SHAFT_TIP: f64 = 0.05;

/// The sacks in the cart: metres east and south of the bed's middle, the bearing of the
/// neck in radians, and the size as a share of a full sack.
const SACKS: [(f64, f64, f64, f64); 3] = [
  (-0.35, 0.55, 1.5, 1.0),
  (0.3, 0.75, 1.75, 0.95),
  (-0.05, -0.1, 0.3, 1.0),
];

/// Radius of the linchpin and how far it stands out of the axle's arm, in metres.
const LINCHPIN: (f64, f64) = (0.012, 0.1);

/// How far past the nave the axle's iron arm ends, in metres.
const ARM: f64 = 0.03;

/// Seed of the boards' weathering. Any fixed number serves.
const SEED: u32 = 7_201;

/// How far the cart is tipped forward, in radians, so that the shafts' tips rest on
/// the ground: the shafts' line passes `above` the axle and their tips are `ahead`.
fn tip(above: f64, ahead: f64) -> f64 {
  let reach = above.hypot(ahead);

  ((SHAFT_TIP - WHEEL.radius) / reach).clamp(-1.0, 1.0).acos() - ahead.atan2(above)
}

/// Builds the cart, its shafts to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let timber = Paint::new(TIMBER, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let boards = Paint::new(BOARD_BROWN, Surface::Wood);
  let iron = Paint::new(IRON, Surface::Metal);
  let (width, length) = BED;
  // Heights in the body's own level space, measured from the axle's middle.
  let sole_top = AXLE / 2.0 + SOLE.1;
  let floor = sole_top + BEARER.0;
  let (front, back) = (length / 2.0 - BED_BACK, -length / 2.0 - BED_BACK);
  let tipped = tip(AXLE / 2.0 + SOLE.1 / 2.0, front + SHAFT);
  let body = Frame::IDENTITY
    .turned_about(Vec3::X, tipped)
    .moved(Vec3::Y * WHEEL.radius);
  let reach = TRACK + WHEEL.nave.1 / 2.0;

  // Tipped, the body is shorter on the ground than it is long.
  let (south, north) = ((front + SHAFT) * tipped.cos(), back * tipped.cos());

  kit.collide(Collider::rect(
    0.0,
    (south + north) / 2.0,
    reach,
    (south - north) / 2.0,
    WHEEL.radius + floor + SIDE * tipped.cos(),
  ));

  for side in [-1.0, 1.0] {
    kit.within(Wheel::on_axle(
      Vec3::new(side * TRACK, WHEEL.radius, 0.0),
      side,
    ));
    WHEEL.add(&mut kit, &timber);

    if kit.is_near() {
      let end = WHEEL.nave.1 / 2.0 + ARM;

      kit.rod(
        (Vec3::ZERO, AXLE / 3.0),
        (Vec3::Y * end, AXLE / 3.0),
        ROUND_SIDES,
        &iron,
      );
      kit.rod(
        (Vec3::new(-LINCHPIN.1, end - ARM / 2.0, 0.0), LINCHPIN.0),
        (Vec3::new(LINCHPIN.1, end - ARM / 2.0, 0.0), LINCHPIN.0),
        THIN_SIDES,
        &iron,
      );
    }
  }

  kit.within(body);

  if kit.is_horizon() {
    kit.boxed([width, floor + SIDE, length], Vec3::Z * -BED_BACK, &timber);

    for side in [-1.0, 1.0] {
      let from = Vec3::new(side * SOLE.2, AXLE / 2.0 + SOLE.1 / 2.0, front);
      let to = Vec3::new(side * SHAFT_TIP_ASIDE, from.y, front + SHAFT);

      kit.add(
        &crate::shape::tube(&[(from, SOLE.1), (to, 0.0)], 3),
        &dark,
        Shading::Flat,
      );
    }

    kit.outside();

    return kit.finish();
  }

  // The axle bed, the two soles on it, and the bearers across them.
  kit.timber_at(
    [TRACK * 2.0 - WHEEL.nave.1, AXLE, AXLE],
    Vec3::Y * (-AXLE / 2.0),
    &dark,
  );

  for side in [-1.0, 1.0] {
    kit.timber_at(
      [SOLE.0, SOLE.1, length],
      Vec3::new(side * SOLE.2, AXLE / 2.0, -BED_BACK),
      &dark,
    );

    // The shaft: the sole carried on forward, drawn in toward the horse and thinned.
    let (w, t) = (SOLE.0 / 2.0, SOLE.1 / 2.0);
    let from = Vec3::new(side * SOLE.2, AXLE / 2.0 + t, front);
    let to = Vec3::new(side * SHAFT_TIP_ASIDE, AXLE / 2.0 + t, front + SHAFT);
    let pieces = kit.bands(6);
    let stations: Vec<Station> = (0..=pieces)
      .map(|piece| {
        let share = real(piece) / real(pieces);
        // An ease, so the shaft leaves the body straight and curves in.
        let eased = share * share * (3.0 - 2.0 * share);

        Station {
          at: Vec3::new(
            from.x + (to.x - from.x) * eased,
            from.y,
            from.z + (to.z - from.z) * share,
          ),
          scale: 1.0 - (1.0 - SHAFT_TAPER) * share,
        }
      })
      .collect();

    kit.add(
      &sweep(
        &[(-w, -t), (w, -t), (w, t), (-w, t)],
        &stations,
        Vec3::Y,
        false,
      ),
      &dark,
      Shading::Soft,
    );

    if kit.is_near() {
      // The iron staple the harness's tug chain hooks to.
      kit.rod(
        (to + Vec3::new(0.0, t * SHAFT_TAPER, -0.25), LINCHPIN.0),
        (
          to + Vec3::new(0.0, t * SHAFT_TAPER + 0.05, -0.2),
          LINCHPIN.0,
        ),
        THIN_SIDES,
        &iron,
      );
    }
  }

  if kit.is_close() {
    for bearer in 0..BEARER.1 {
      let along = back + BEARER.0 + (length - 2.0 * BEARER.0) * real(bearer) / real(BEARER.1 - 1);

      kit.timber_at(
        [width, BEARER.0, BEARER.0],
        Vec3::new(0.0, sole_top, along),
        &timber,
      );
    }
  } else {
    kit.boxed(
      [width, BEARER.0, length],
      Vec3::new(0.0, sole_top, -BED_BACK),
      &timber,
    );
  }

  kit.boards(
    &Boards {
      width,
      length,
      thickness: FLOOR.0,
      board: FLOOR.1,
      gap: FLOOR.2,
    },
    &Frame::at(Vec3::new(0.0, floor, -BED_BACK)),
    &timber,
    SEED,
  );

  let top = floor + FLOOR.0;
  // A wall of boards stood on edge: the boards' own z runs along the wall.
  let standing = |along: Vec3, out: Vec3, at: Vec3| Frame {
    x: Vec3::Y,
    y: out,
    z: along,
    origin: at,
  };

  for side in [-1.0, 1.0] {
    let face = side * (width / 2.0 - BOARD.0);
    let wall = Boards {
      width: SIDE,
      length,
      thickness: BOARD.0,
      board: BOARD.1,
      gap: BOARD.2,
    };

    kit.boards(
      &wall,
      &standing(
        Vec3::Z * side,
        Vec3::X * side,
        Vec3::new(face, top + SIDE / 2.0, -BED_BACK),
      ),
      &boards,
      SEED + 1,
    );

    if kit.shows(STAKE.0 * 2.0) {
      for stake in 0..STAKE.1 {
        let along = back + STAKE.0 + (length - 2.0 * STAKE.0) * real(stake) / real(STAKE.1 - 1);

        kit.timber_at(
          [STAKE.0, SIDE + BEARER.0 + STAKE.0, STAKE.0],
          Vec3::new(side * (width / 2.0 + STAKE.0 / 2.0), sole_top, along),
          &dark,
        );
      }
    }

    kit.timber_at(
      [STAKE.0 + BOARD.0, STAKE.0 * 0.7, length + STAKE.0],
      Vec3::new(
        side * (width / 2.0 + (STAKE.0 - BOARD.0) / 2.0),
        top + SIDE,
        -BED_BACK,
      ),
      &dark,
    );
  }

  for (end, tall) in [(front, SIDE), (back, SIDE * 0.7)] {
    let inward = if end > 0.0 { -1.0 } else { 1.0 };
    let wall = Boards {
      width: tall,
      length: width - 2.0 * BOARD.0,
      thickness: BOARD.0,
      board: BOARD.1,
      gap: BOARD.2,
    };

    kit.boards(
      &wall,
      &standing(
        Vec3::X * -inward,
        Vec3::Z * -inward,
        Vec3::new(0.0, top + tall / 2.0, end + inward * BOARD.0),
      ),
      &boards,
      SEED + 2,
    );
  }

  for (number, (east, south, turn, size)) in SACKS.into_iter().enumerate() {
    let place = lying(Vec3::new(east, top, south - BED_BACK), turn, size);

    sack(&mut kit, &place, size, 1.0 - 0.05 * real(number));
  }

  kit.outside();
  kit.finish()
}
