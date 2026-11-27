//! A village pond: a shallow, irregular sheet of water inside a muddy margin, with
//! reeds growing along part of its edge.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::Model;
use crate::number::nearest;

use crate::landmark::kit::{Kit, Section, loft, rock_paint};
use crate::landmark::palette::{FIELD_STONE, MUD, REED_GREEN, WATER};

/// How far the pond's edge wanders in and out of a plain oval, as shares of its
/// radius, for the two- and three-lobed parts of its outline: a pond trodden out by
/// cattle is never round.
const LOBES: (f64, f64) = (0.1, 0.07);

/// Height of the crest of the trodden bank above the ground, in metres: low enough
/// to walk over without a step.
const BANK: f64 = 0.07;

/// Where the bank's crest and the water's edge lie, as shares of the pond's radius.
const BANK_AT: (f64, f64) = (0.93, 0.82);

/// Height of the water's surface above the ground, in metres: just proud of it, so
/// the land's own surface never shows through.
const WATER_HEIGHT: f64 = 0.035;

/// How many sides the pond's outline has up close.
const SIDES: usize = 64;

/// Height of the reeds and width of a reed's leaf, in metres. Common reed stands 1.5
/// to 3 m; at a pond that cattle drink from it is grazed and trampled to the lower
/// end of that.
const REED: (f64, f64) = (1.7, 0.025);

/// How many reeds stand on each metre of the pond's edge where they grow, up close.
const REEDS_PER_METRE: f64 = 150.0;

/// The share of the pond's edge that is reeded: the rest is kept open by drinking
/// beasts.
const REEDED: f64 = 0.55;

/// Where the reeds stand, as shares of the pond's radius: from the shallows to the
/// bank's inner slope.
const REED_BELT: (f64, f64) = (0.7, 0.9);

/// How far the reeds are moved by the wind at their tips, 0 to 1: they are stiff.
const REED_WIND: f64 = 0.7;

/// How many stones lie on the open bank, and their radius in metres.
const STONES: (usize, f64) = (5, 0.16);

/// Seed of the outline, the reeds and the stones. Any fixed number serves.
const SEED: u32 = 7_303;

/// How far out the pond's edge lies at an angle round it, as a share of its radius.
fn edge(angle: f64) -> f64 {
  1.0 - LOBES.0 - LOBES.1
    + LOBES.0 * (2.0 * angle + 0.6).sin()
    + LOBES.1 * (3.0 * angle + 2.1).sin()
}

/// True where reeds grow at an angle round the pond: in two beds, on the sides away
/// from the south, where beasts and people come to the water.
fn reeded(angle: f64) -> bool {
  let turn = angle.rem_euclid(TAU) / TAU;

  turn > 0.5 - REEDED / 4.0 && turn < 0.5 + REEDED / 2.0 || turn > 1.0 - REEDED / 4.0
}

/// Builds a pond `width` metres along x and `depth` metres along z.
pub(super) fn build(width: f64, depth: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let (half_x, half_z) = (width / 2.0, depth / 2.0);
  let sides = kit.sides(SIDES).max(8);
  let ring =
    |up: f64, share: f64| Section::level(Vec3::Y * up, half_x * share, half_z * share, 0.0);
  let outline = |_: usize, angle: f64| edge(angle);
  let water = Paint::new(WATER, Surface::Water);

  if kit.is_horizon() {
    // Bank and water in one: its sloping side stands for the muddy bank and its top
    // for the water, each face with corners of its own so that the colour each is
    // painted (see `built_alike`) is not shared across the water's edge.
    kit.add(
      &loft(
        &[ring(0.0, 1.0), ring(WATER_HEIGHT, BANK_AT.0)],
        sides,
        outline,
      ),
      &water,
      Shading::Flat,
    );
  } else {
    kit.add(
      &loft(
        &[
          ring(0.0, 1.0),
          ring(BANK, BANK_AT.0),
          ring(WATER_HEIGHT / 2.0, BANK_AT.1),
        ],
        sides,
        outline,
      ),
      &Paint::new(MUD, Surface::Earth).mottled(0.1),
      Shading::Round,
    );
    kit.add(
      &loft(
        &[
          ring(0.0, BANK_AT.1 + 0.03),
          ring(WATER_HEIGHT, BANK_AT.1 + 0.03),
        ],
        sides,
        outline,
      ),
      &water,
      Shading::Soft,
    );
  }

  let around = TAU * (half_x + half_z) / 2.0;
  let reeds = nearest(around * REEDED * REEDS_PER_METRE);
  let green = Paint::new(REED_GREEN, Surface::Leaf).blown(Wind::Rising {
    foot: 0.0,
    top: REED.0 / REED_WIND,
  });

  kit.blades(
    reeds,
    REED,
    |chance| {
      let mut angle = chance.angle();

      // Draw again until the place is in a reed bed; the beds cover over half the edge.
      for _ in 0..8 {
        if reeded(angle) {
          break;
        }

        angle = chance.angle();
      }

      let out = edge(angle) * chance.between(REED_BELT.0, REED_BELT.1);

      Vec3::new(
        half_x * out * angle.cos(),
        WATER_HEIGHT / 2.0,
        half_z * out * angle.sin(),
      )
    },
    &green,
    SEED,
  );

  if kit.shows(STONES.1) {
    let mut chance = crate::landmark::kit::Chance::new(SEED, 9);

    for stone in 0..STONES.0 {
      let angle = TAU * (0.1 + 0.3 * chance.unit());
      let out = edge(angle) * BANK_AT.0;
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(1.0, 0.6, 0.8))
        .turned_y(chance.angle())
        .moved(Vec3::new(
          half_x * out * angle.cos(),
          STONES.1 * 0.3,
          half_z * out * angle.sin(),
        ));

      kit.rock(
        STONES.1 * chance.between(0.6, 1.2),
        2,
        0.25,
        SEED + u32::try_from(stone).unwrap_or(0),
        &frame,
        &rock_paint(FIELD_STONE),
      );
    }
  }

  kit.finish()
}
