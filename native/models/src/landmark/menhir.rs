//! A menhir: one tall leaning stone inside a ring of small ones.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::lump;

use super::kit::{Kit, rock_paint};
use super::palette::{FIELD_STONE, GREY_STONE, LICHEN};

/// Height of the great stone above the ground, in metres. Most standing stones are 2 to
/// 6 m; the browser version's 8 m is among the very largest in the world. 4.5 m is two
/// and a half times the avatar: plainly raised by many hands, and still usual.
const HEIGHT: f64 = 4.5;

/// Width of the stone at its foot, in metres: the browser version's 1.5 m by 8 m slab
/// kept in proportion to the wider foot a 4.5 m stone needs to stand.
const WIDTH: f64 = 1.3;

/// Thickness of the stone at its foot, in metres: two thirds of its width, as the
/// browser version's 1.0 is of 1.5.
const DEPTH: f64 = 0.85;

/// How far the stone is set into the ground, in metres: so no daylight shows under its
/// lumpy foot.
const BURIED: f64 = 0.3;

/// The stone's width at its top as a share of its width at the foot: rough-hewn stones
/// are "thicker at the foot" (menhir.js).
const TOP_SHARE: f64 = 0.62;

/// How far the stone leans from upright, in radians. Same value as `rz` in
/// `renderer/models/landmarks/menhir.js`.
const LEAN: f64 = 0.07;

/// The power the round lump's cross-section is raised to, to square it toward a slab:
/// 1 leaves it round, 0 would make it a box. 0.55 keeps weathered arrises.
const SQUARING: f64 = 0.55;

/// The power a ball's radius at each height is raised to, to stand its sides up: 1
/// leaves the ball's pointed ends, 0 would make a cylinder. 0.3 leaves a blunt,
/// shouldered head.
const BLUNTING: f64 = 0.3;

/// How deeply the stone's faces are chipped, as a share of its size: rough-hewn, never
/// dressed.
const CHIPPING: f64 = 0.035;

/// How far the stone's swellings and hollows push it out of true, as a share.
const LUMPINESS: f64 = 0.1;

/// How many times the stone's surface is cut finer up close: 3 gives 1,280 faces.
const CUTS: u32 = 3;

/// Seed of the great stone's shape. Any fixed number serves.
const SEED: u32 = 8_101;

/// How many small stones ring the great one. Same value as in menhir.js.
const RING_STONES: usize = 7;

/// Radius of the ring, in metres. Same value as in menhir.js.
const RING_RADIUS: f64 = 2.8;

/// Radius of the smallest ring stone, in metres: a kerb stone two men could roll.
/// (menhir.js has 0.4 to 0.64, boulders a metre and more across.)
const RING_STONE: f64 = 0.26;

/// How much larger each of the five sizes of ring stone is than the last, in metres.
/// (menhir.js has 0.06.)
const RING_STONE_STEP: f64 = 0.045;

/// The ring stones come in this many sizes, taken in the order this stride gives.
/// Same values as `i * 37 % 5` in menhir.js.
const RING_SIZES: usize = 5;

/// See [`RING_SIZES`].
const RING_STRIDE: usize = 37;

/// The ring stones come in this many shapes. Same value as `i % 3` in menhir.js.
const RING_SHAPES: usize = 3;

/// How squat a ring stone is at its squattest, as height over width. Same value as in
/// menhir.js.
const RING_SQUAT: f64 = 0.8;

/// How much taller each of the three shapes of ring stone is than the last. Same value
/// as in menhir.js.
const RING_SQUAT_STEP: f64 = 0.25;

/// How high a ring stone's middle sits, as a share of its radius: just under half, so
/// it beds into the turf. Same value as in menhir.js, near enough (0.55 of a squatter
/// stone).
const RING_BEDDING: f64 = 0.45;

/// Where the three patches of lichen sit, as shares of the stone's height.
const LICHEN_HEIGHTS: [f64; 3] = [0.3, 0.48, 0.66];

/// Radius of a patch of lichen, in metres: a hand-span colony grown together over
/// centuries.
const LICHEN_RADIUS: f64 = 0.34;

/// How thin a patch of lichen is, as a share of its radius: a crust.
const LICHEN_FLATNESS: f64 = 0.07;

/// The stone's half width, half thickness at a share of its height, as a share of those
/// at the foot.
fn taper(share: f64) -> f64 {
  1.0 - (1.0 - TOP_SHARE) * share.clamp(0.0, 1.0)
}

/// Builds the menhir.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = rock_paint(GREY_STONE);
  let lean = Frame::IDENTITY.turned_about(Vec3::Z, -LEAN);

  if kit.is_horizon() {
    kit.boxed(
      [WIDTH * TOP_SHARE, HEIGHT, DEPTH * TOP_SHARE],
      Vec3::ZERO,
      &stone,
    );

    return kit.finish();
  }

  let great = lump(1.0, detail.cuts(CUTS), LUMPINESS, SEED)
    .roughened(Vec3::ZERO, CHIPPING, SEED)
    .bent(|point| {
      let share = (point.y + 1.0) / 2.0;
      let girth = taper(share);
      // A ball pinches to a point at top and bottom; raising its radius at each height
      // to a small power stands its sides up into a slab with a blunt head.
      let around = point.x.hypot(point.z).max(f64::MIN_POSITIVE);
      let stood = around.powf(BLUNTING) / around;
      let squared = |part: f64| part.signum() * (part.abs() * stood).powf(SQUARING);

      Vec3::new(
        squared(point.x) * WIDTH / 2.0 * girth,
        (HEIGHT + BURIED) * share - BURIED,
        squared(point.z) * DEPTH / 2.0 * girth,
      )
    })
    .placed(&lean);

  kit.add(&great, &stone, Shading::Soft);
  kit.collide(Collider::round(0.0, 0.0, WIDTH / 2.0, HEIGHT));

  if kit.shows(LICHEN_RADIUS) {
    let lichen = Paint::new(LICHEN, Surface::Stone);

    for (at, share) in LICHEN_HEIGHTS.into_iter().enumerate() {
      let aside = (real(at) - 1.0) * LICHEN_RADIUS;
      let face = Vec3::new(aside, HEIGHT * share, -DEPTH / 2.0 * taper(share));
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(
          1.0,
          1.0 + real(at) * LICHEN_FLATNESS,
          LICHEN_FLATNESS,
        ))
        .moved(face)
        .then(&lean);

      kit.rock(LICHEN_RADIUS, 1, LUMPINESS, SEED + 1, &frame, &lichen);
    }
  }

  for at in 0..RING_STONES {
    let turn = TAU * real(at) / real(RING_STONES);
    // The same odd sequence of sizes as menhir.js: `i * 37 % 5`.
    let size = RING_STONE + real(at * RING_STRIDE % RING_SIZES) * RING_STONE_STEP;
    let squat = RING_SQUAT + real(at % RING_SHAPES) * RING_SQUAT_STEP;
    let place = Vec3::new(
      turn.cos() * RING_RADIUS,
      size * RING_BEDDING,
      turn.sin() * RING_RADIUS,
    );
    let frame = Frame::IDENTITY
      .scaled(Vec3::new(1.0, squat, 1.0))
      .moved(place);
    let seed = SEED + 2 + u32::try_from(at).unwrap_or(0);

    kit.rock(
      size,
      CUTS - 1,
      LUMPINESS * 2.0,
      seed,
      &frame,
      &rock_paint(FIELD_STONE),
    );
    kit.collide(Collider::round(place.x, place.z, size, size * squat));
  }

  kit.finish()
}
