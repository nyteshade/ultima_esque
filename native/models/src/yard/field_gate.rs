//! A five-barred field gate hung between two posts.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Kit, THIN_SIDES};
use crate::landmark::palette::{IRON, POST_BROWN, RAIL_BROWN};

/// Width of the gate between its posts, in metres: 10 ft, wide enough for a loaded
/// wagon.
const WIDTH: f64 = 3.05;

/// Height of the gate's top bar, in metres: 4 ft.
const HEIGHT: f64 = 1.22;

/// Heights of the middles of the five bars, in metres: closer together low down,
/// where lambs push.
const BARS: [f64; 5] = [0.18, 0.36, 0.58, 0.86, 1.17];

/// Height and thickness of a bar, in metres: the top bar is half as deep again.
const BAR: (f64, f64) = (0.09, 0.03);

/// Width and thickness of the two stiles (the heel, at the hinges, and the head), in
/// metres.
const STILE: (f64, f64) = (0.1, 0.075);

/// Side and height of the gate posts, in metres: 8 in oak, the hanging post bearing
/// the whole gate.
const POST: (f64, f64) = (0.2, 1.5);

/// Height of the gate's foot above the ground, in metres.
const CLEAR: f64 = 0.1;

/// Radius of the hinges' iron and of the latch, in metres.
const IRONWORK: f64 = 0.012;

/// Builds the gate, shut, running along x with its hinges to the west.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let oak = Paint::new(RAIL_BROWN, Surface::Wood);
  let post = Paint::new(POST_BROWN, Surface::Wood);
  let iron = Paint::new(IRON, Surface::Metal);
  let half = WIDTH / 2.0;
  let reach = half + POST.0;

  kit.collide(Collider::rect(0.0, 0.0, reach, POST.0 / 2.0, HEIGHT));

  for side in [-1.0, 1.0] {
    kit.timber_at(
      [POST.0, POST.1, POST.0],
      Vec3::X * (side * (half + POST.0 / 2.0)),
      &post,
    );

    if !kit.is_horizon() {
      kit.timber_at(
        [
          STILE.0,
          HEIGHT - CLEAR + if side < 0.0 { 0.12 } else { 0.0 },
          STILE.1,
        ],
        Vec3::new(side * (half - STILE.0 / 2.0 - 0.02), CLEAR, 0.0),
        &oak,
      );
    }
  }

  for (number, height) in BARS.into_iter().enumerate() {
    // On the horizon the gate is its top, middle and bottom bars.
    if kit.is_horizon() && number % 2 == 1 {
      continue;
    }

    let deep = if number + 1 == BARS.len() {
      BAR.0 * 1.5
    } else {
      BAR.0
    };

    kit.timber_at(
      [WIDTH - 0.04 - STILE.0, deep, BAR.1],
      Vec3::Y * (height - deep / 2.0),
      &oak,
    );
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  // The brace from the foot of the heel up to the top bar, and two uprights.
  let (foot, top) = (
    Vec3::new(-half + STILE.0, BARS[0], BAR.1),
    Vec3::new(half - STILE.0, BARS[4] - BAR.0, BAR.1),
  );

  kit.beam(foot, top, BAR.1, BAR.0 * 0.8, &oak);
  kit.beam(
    Vec3::new(-half + STILE.0, BARS[4], -BAR.1),
    Vec3::new(0.0, BARS[0], -BAR.1),
    BAR.1,
    BAR.0 * 0.8,
    &oak,
  );
  kit.beam(
    Vec3::new(0.0, BARS[0], -BAR.1),
    Vec3::new(0.0, BARS[4], -BAR.1),
    BAR.0 * 0.8,
    BAR.1,
    &oak,
  );

  if kit.is_near() {
    for height in [BARS[0], BARS[4]] {
      // A strap hinge: a band along the bar and a pin in the post.
      kit.boxed(
        [0.5, 0.035, 0.008],
        Vec3::new(-half + 0.25, height - 0.017, STILE.1 / 2.0 + 0.004),
        &iron,
      );
      kit.rod(
        (
          Vec3::new(-half - 0.01, height - 0.06, STILE.1 / 2.0),
          IRONWORK,
        ),
        (
          Vec3::new(-half - 0.01, height + 0.06, STILE.1 / 2.0),
          IRONWORK,
        ),
        THIN_SIDES,
        &iron,
      );
    }

    kit.rod(
      (
        Vec3::new(half - 0.25, BARS[3] + 0.08, STILE.1 / 2.0 + 0.01),
        IRONWORK,
      ),
      (
        Vec3::new(half + 0.04, BARS[3] + 0.08, STILE.1 / 2.0 + 0.01),
        IRONWORK,
      ),
      THIN_SIDES,
      &iron,
    );
  }

  kit.finish()
}
