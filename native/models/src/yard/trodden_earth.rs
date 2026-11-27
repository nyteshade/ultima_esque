//! A patch of trodden earth: the bare, beaten ground of a yard, a bailey or the worn
//! middle of a green.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::nearest;

use crate::landmark::kit::{Chance, Kit, Section, loft, rock_paint};
use crate::landmark::palette::{EARTH, FIELD_STONE};

/// How far the patch's edge wanders in and out of a plain oval, as shares of its
/// radius, for the two-, three- and five-lobed parts of its outline: feet wear no
/// straight line.
const LOBES: (f64, f64, f64) = (0.06, 0.05, 0.03);

/// Height of the patch's middle above the ground, in metres: just proud of it, so the
/// land's own surface never shows through, and nothing to trip on.
const HEIGHT: f64 = 0.03;

/// How far in from the edge the patch reaches its height, as a share of its radius:
/// it feathers into the grass.
const FEATHER: f64 = 0.9;

/// How much lighter beaten earth is than tilled soil, as a factor: dry and packed.
const BEATEN: f64 = 1.45;

/// How far its colour wanders, as a share: puddled hollows and dusty rises.
const MOTTLE: f64 = 0.12;

/// How many sides the patch's outline has up close.
const SIDES: usize = 48;

/// How many pebbles lie in each square metre of it up close, and a pebble's radius
/// in metres.
const PEBBLES: (f64, f64) = (0.6, 0.03);

/// Seed of the pebbles. Any fixed number serves.
const SEED: u32 = 8_201;

/// How far out the patch's edge lies at an angle round it, as a share of its radius.
fn edge(angle: f64) -> f64 {
  1.0 - LOBES.0 - LOBES.1 - LOBES.2
    + LOBES.0 * (2.0 * angle + 1.1).sin()
    + LOBES.1 * (3.0 * angle + 0.4).sin()
    + LOBES.2 * (5.0 * angle + 2.6).sin()
}

/// Builds a patch `width` metres along x and `depth` metres along z.
pub(super) fn build(width: f64, depth: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let (half_x, half_z) = (width / 2.0, depth / 2.0);
  let earth = Paint::new(EARTH, Surface::Earth)
    .toned(BEATEN)
    .mottled(MOTTLE);
  let ring =
    |up: f64, share: f64| Section::level(Vec3::Y * up, half_x * share, half_z * share, 0.0);

  kit.add(
    &loft(
      &[ring(0.0, 1.0), ring(HEIGHT, FEATHER)],
      kit.sides(SIDES).max(8),
      |_, angle| edge(angle),
    ),
    &earth,
    Shading::Round,
  );

  if kit.is_near() {
    let mut chance = Chance::new(SEED, 0);

    for _ in 0..nearest(width * depth * PEBBLES.0) {
      let angle = chance.angle();
      let out = edge(angle) * FEATHER * chance.unit().sqrt();
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(1.0, 0.5, 0.8))
        .turned_y(chance.angle())
        .moved(Vec3::new(
          half_x * out * angle.cos(),
          HEIGHT,
          half_z * out * angle.sin(),
        ));

      kit.rock(
        PEBBLES.1 * chance.between(0.5, 1.3),
        1,
        0.2,
        chance.seed(),
        &frame,
        &rock_paint(FIELD_STONE),
      );
    }
  }

  kit.finish()
}
