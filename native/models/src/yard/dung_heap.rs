//! A dung heap: the midden of a farmyard, strawy, with a fork stuck in it.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;

use crate::landmark::kit::{Kit, THIN_SIDES};
use crate::landmark::palette::{IRON, STRAW, TIMBER};

/// Half the heap's length and width and its height, in metres: a winter's mucking
/// out of a byre for four beasts, three cartloads.
const HEAP: (f64, f64, f64) = (1.7, 1.2, 0.95);

/// Colour of rotting dung and straw.
const DUNG: [u8; 3] = [0x4a, 0x3a, 0x24];

/// How lumpy the heap is, as a share: forkfuls thrown on as they came.
const LUMPY: f64 = 0.3;

/// How many straws show in the heap up close, and a straw's length and width in
/// metres.
const STRAWS: (usize, f64, f64) = (1_600, 0.12, 0.014);

/// Length of the dung fork's shaft, in metres, and its radius.
const FORK: (f64, f64) = (1.3, 0.016);

/// Length of the fork's three tines, in metres, and how far apart they are.
const TINES: (f64, f64) = (0.28, 0.07);

/// How many times the heap's lump is cut up close: each cut makes four facets of one.
const HEAP_CUTS: u32 = 3;

/// How many rings and sides the heap's dome is drawn in on the horizon.
const HORIZON_RINGS: usize = 3;

/// How many sides the heap's dome has on the horizon, up close: the kit halves it at
/// each level.
const HORIZON_SIDES: usize = 64;

/// Seed of the heap. Any fixed number serves.
const SEED: u32 = 7_804;

/// Builds the dung heap.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let (long, wide, tall) = HEAP;
  let dung = Paint::new(DUNG, Surface::Earth).mottled(0.15).shaded(0.2);
  let frame = Frame::IDENTITY.scaled(Vec3::new(long, tall, wide));

  kit.collide(Collider::rect(0.0, 0.0, long * 0.8, wide * 0.8, tall * 0.7));
  // A lump of one metre, stretched to the heap; only its upper half is above ground.
  if kit.is_horizon() {
    // The heap as a smooth dome over the ground, its faces turned to the sky as the
    // lumpy heap's are on the whole: an uncut lump is an octahedron, a third narrower
    // from the side and with its top one flat face, and half of it under the ground.
    let profile: Vec<(f64, f64)> = (0..=HORIZON_RINGS)
      .map(|ring| {
        let angle = FRAC_PI_2 * real(ring) / real(HORIZON_RINGS);

        (angle.cos(), angle.sin())
      })
      .collect();

    // Its lumps stand out of round by up to `LUMPY`; the dome reaches their tops.
    let lumps = Frame::IDENTITY.scaled(Vec3::new(long, tall * (1.0 + LUMPY), wide));

    kit.place(
      kit.turned(&profile, HORIZON_SIDES),
      &lumps,
      &dung,
      Shading::Round,
    );

    return kit.finish();
  }

  kit.rock(1.0, HEAP_CUTS, LUMPY, SEED, &frame, &dung);

  // The fork, thrust in near the top and left standing aslant.
  let foot = Vec3::new(0.3, tall * 0.75, 0.2);
  let along = Vec3::new(0.25, 0.95, 0.1).unit_or(Vec3::Y);
  let iron = Paint::new(IRON, Surface::Metal);

  kit.rod(
    (foot + along * TINES.0, FORK.1),
    (foot + along * (TINES.0 + FORK.0), FORK.1),
    THIN_SIDES,
    &Paint::new(TIMBER, Surface::Wood),
  );

  // The straw sticking out of the heap is kept at every level but the horizon, fewer
  // and broader farther off: its pale ends are a twentieth of what the heap shows.
  kit.blades(
    STRAWS.0,
    (STRAWS.1, STRAWS.2),
    |chance| {
      let turn = chance.angle();
      let out = chance.unit().sqrt() * 0.9;
      let height = (1.0 - out * out).max(0.0).sqrt() * tall * 0.85;

      Vec3::new(long * out * turn.cos(), height, wide * out * turn.sin())
    },
    &Paint::new(STRAW, Surface::Thatch),
    SEED,
  );

  if kit.is_near() {
    for tine in [-1.0, 0.0, 1.0] {
      let aside = Vec3::Z * (tine * TINES.1);

      kit.rod(
        (foot + aside, FORK.1 * 0.3),
        (foot + along * TINES.0 + aside * 0.6, FORK.1 * 0.5),
        THIN_SIDES,
        &iron,
      );
    }
  }

  kit.finish()
}
