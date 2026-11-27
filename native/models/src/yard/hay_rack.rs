//! A hay rack: a trough of bars on legs, filled with hay for beasts to pull at.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::prism;

use crate::landmark::kit::{Kit, THIN_SIDES};
use crate::landmark::palette::{POST_BROWN, RAIL_BROWN, STRAW};

/// Length of the rack, in metres: 7 ft, for four cattle a side.
const LENGTH: f64 = 2.1;

/// Half the width of the rack at its top rails, in metres, and the height of those
/// rails: a beast's muzzle reaches hay held at 0.7 to 1.2 m.
const TOP: (f64, f64) = (0.42, 1.2);

/// Height of the bottom rail the bars meet at, in metres.
const FOOT: f64 = 0.6;

/// Side of a leg and of a rail, in metres.
const TIMBER: (f64, f64) = (0.08, 0.06);

/// How far apart the bars are, in metres: 4 in, so hay is pulled through, not
/// thrown out.
const BAR_APART: f64 = 0.1;

/// Radius of a bar, in metres.
const BAR: f64 = 0.012;

/// How far above the top rails the hay is heaped, in metres.
const HEAPED: f64 = 0.15;

/// How many wisps of hay stick out up close, and a wisp's length and width in metres.
const WISPS: (usize, f64, f64) = (500, 0.14, 0.02);

/// Seed of the hay. Any fixed number serves.
const SEED: u32 = 7_803;

/// Builds the rack, its length along x.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let leg = Paint::new(POST_BROWN, Surface::Wood);
  let rail = Paint::new(RAIL_BROWN, Surface::Wood);
  let hay = Paint::new(STRAW, Surface::Thatch).mottled(0.1);
  let half = LENGTH / 2.0;

  kit.collide(Collider::rect(0.0, 0.0, half, TOP.0, TOP.1));

  // The hay: a wedge filling the rack, heaped over the top.
  let wedge = [
    (0.0, FOOT + TIMBER.1),
    (TOP.0 * 0.95, TOP.1),
    (TOP.0 * 0.5, TOP.1 + HEAPED),
    (-TOP.0 * 0.5, TOP.1 + HEAPED),
    (-TOP.0 * 0.95, TOP.1),
  ];

  kit.add(
    &prism(
      &wedge,
      Vec3::X * (-half + TIMBER.0),
      Vec3::X * (half - TIMBER.0),
      Vec3::Y,
    ),
    &hay,
    Shading::Soft,
  );

  for end in [-1.0, 1.0] {
    for side in [-1.0, 1.0] {
      kit.beam(
        Vec3::new(end * (half - TIMBER.0 / 2.0), 0.0, side * TOP.0 * 0.8),
        Vec3::new(end * (half - TIMBER.0 / 2.0), TOP.1, side * TOP.0),
        TIMBER.0,
        TIMBER.0,
        &leg,
      );
    }
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  for side in [-1.0, 1.0] {
    kit.timber_at(
      [LENGTH, TIMBER.1, TIMBER.1],
      Vec3::new(0.0, TOP.1 - TIMBER.1, side * TOP.0),
      &rail,
    );
  }

  kit.timber_at([LENGTH, TIMBER.1, TIMBER.1], Vec3::Y * FOOT, &rail);

  if kit.shows(BAR_APART) {
    let bars = crate::number::whole((LENGTH - 2.0 * TIMBER.0) / BAR_APART);

    for bar in 0..=bars {
      let x = (LENGTH - 2.0 * TIMBER.0) * (real(bar) / real(bars.max(1)) - 0.5);

      for side in [-1.0, 1.0] {
        kit.rod(
          (Vec3::new(x, FOOT + TIMBER.1 / 2.0, 0.0), BAR),
          (Vec3::new(x, TOP.1 - TIMBER.1 / 2.0, side * TOP.0), BAR),
          THIN_SIDES,
          &rail,
        );
      }
    }
  }

  // The wisps that hang out between the bars, kept at every level but the horizon,
  // fewer and broader farther off: they are the rack's ragged outline.
  {
    kit.blades(
      WISPS.0,
      (WISPS.1, WISPS.2),
      |chance| {
        let up = chance.unit();

        Vec3::new(
          chance.about(half - TIMBER.0),
          FOOT + (TOP.1 + HEAPED - FOOT) * up,
          chance.about(TOP.0 * up),
        )
      },
      &hay.blown(Wind::Even(0.3)),
      SEED,
    );
  }

  kit.finish()
}
