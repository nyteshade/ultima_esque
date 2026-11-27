//! A siege store: stone shot for the engines, piled in a pyramid inside a timber kerb.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::frustum;

use crate::landmark::kit::{Chance, Kit, rock_paint};
use crate::landmark::palette::{DARK_TIMBER, GREY_STONE};

/// Radius of one shot, in metres: a 15 in ball of limestone weighs about 60 kg, the
/// load of a medium trebuchet or a great mangonel.
const SHOT: f64 = 0.19;

/// How many shot lie along each side of the pyramid's foot.
const BASE: usize = 4;

/// How far a shot is out of round, as a share: dressed with a pick to a gauge ring.
const DRESSED: f64 = 0.05;

/// Side of the timbers that kerb the pile, in metres.
const KERB: f64 = 0.12;

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 7_801;

/// Builds the pile.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = rock_paint(GREY_STONE);
  let side = real(BASE) * SHOT * 2.0;
  // Each layer rests in the hollows of the one below: up by the radius times root two.
  let rise = SHOT * std::f64::consts::SQRT_2;
  let top = SHOT * 2.0 + rise * real(BASE - 1);
  let mut chance = Chance::new(SEED, 0);

  kit.collide(Collider::rect(
    0.0,
    0.0,
    side / 2.0 + KERB,
    side / 2.0 + KERB,
    top * 0.6,
  ));

  if kit.is_horizon() {
    kit.add(
      &frustum(side / 2.0 * std::f64::consts::SQRT_2, SHOT, top, 4)
        .placed(&Frame::IDENTITY.turned_y(std::f64::consts::FRAC_PI_4)),
      &stone,
      Shading::Flat,
    );

    return kit.finish();
  }

  for face in [-1.0, 1.0] {
    let off = face * (side / 2.0 + KERB / 2.0);
    let timber = Paint::new(DARK_TIMBER, Surface::Wood);

    kit.timber_at([side + 2.0 * KERB, KERB, KERB], Vec3::Z * off, &timber);
    kit.timber_at([KERB, KERB, side], Vec3::X * off, &timber);
  }

  for layer in 0..BASE {
    let along = BASE - layer;

    for row in 0..along {
      for column in 0..along {
        let at = |index: usize| (real(index) - real(along - 1) / 2.0) * SHOT * 2.0;
        let frame = Frame::IDENTITY.turned_y(chance.angle()).moved(Vec3::new(
          at(column),
          SHOT + rise * real(layer),
          at(row),
        ));

        kit.rock(
          SHOT,
          2,
          DRESSED,
          chance.seed(),
          &frame,
          &stone.toned(chance.tone(0.08)),
        );
      }
    }
  }

  kit.finish()
}
