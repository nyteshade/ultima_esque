//! A stone statue: a robed figure with a sword and a book, standing on a moulded
//! pedestal.

use std::f64::consts::{FRAC_PI_4, SQRT_2};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::{frustum, lathe};

use crate::landmark::kit::{Chance, Kit};
use crate::landmark::palette::{GREY_STONE, LICHEN, STONE_MOTTLE};

use super::statue_drapery::drapery;
use super::statue_figure::{FIGURE_HEIGHT, figure};

/// The pedestal's outline from the ground up: (half its side, height) in metres. A
/// plinth of two steps (the lower 1.6 m square, as in
/// `renderer/interiors/yard/statue.js`), a base moulding, the die (the plain block
/// that would carry an inscription), and a cornice of a cove and a fillet under the
/// slab the figure stands on. The die is 1.1 m square and the whole 1.42 m high, so a
/// life-size-and-a-bit figure's feet are at a grown man's chin.
const PEDESTAL: [(f64, f64); 20] = [
  (0.8, 0.0),
  (0.8, 0.2),
  (0.72, 0.22),
  (0.72, 0.3),
  (0.66, 0.31),
  (0.67, 0.34),
  (0.64, 0.38),
  (0.58, 0.4),
  (0.55, 0.44),
  (0.55, 1.18),
  (0.565, 1.2),
  (0.565, 1.23),
  (0.59, 1.25),
  (0.64, 1.3),
  (0.67, 1.31),
  (0.67, 1.37),
  (0.62, 1.38),
  (0.62, 1.42),
  (0.6, 1.42),
  (0.0, 1.42),
];

/// Height of the pedestal's top, in metres.
const TOP: f64 = 1.42;

/// How much darker the stone's undersides are than its tops, 0 to 1: a century of
/// rain leaves the sheltered faces dirty.
const WEATHERED: f64 = 0.35;

/// How many patches of lichen have taken on the ledges and the shoulders, and the
/// radius of the largest, in metres.
const PATCHES: (usize, f64) = (26, 0.09);

/// Seed of the lichen. Any fixed number serves.
const SEED: u32 = 6_301;

/// Builds the statue, facing south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Stone)
    .mottled(STONE_MOTTLE * 1.5)
    .shaded(WEATHERED);
  let square = Frame::IDENTITY.turned_y(FRAC_PI_4);

  kit.collide(Collider::rect(0.0, 0.0, PEDESTAL[0].0, PEDESTAL[0].0, TOP));

  if kit.is_horizon() {
    // The plinth's steps as one, then the die and its cornice as one block.
    let (plinth, step) = PEDESTAL[3];
    let die = PEDESTAL[PEDESTAL.len() - 2].0;

    kit.boxed([plinth * 2.0, step, plinth * 2.0], Vec3::ZERO, &stone);
    kit.boxed([die * 2.0, TOP - step, die * 2.0], Vec3::Y * step, &stone);
    kit.add(
      &frustum(0.3, 0.12, FIGURE_HEIGHT, 5).moved(Vec3::Y * TOP),
      &stone,
      Shading::Soft,
    );

    return kit.finish();
  }

  // A lathe of four sides is a square; its corners are root two farther out than its
  // faces. Every moulding is kept at every level but the horizon: four sides make
  // them cheap, and dropping every other corner of the profile would turn its level
  // ledges into slopes, lit as no ledge is.
  let outline: Vec<(f64, f64)> = PEDESTAL
    .iter()
    .map(|&(half, up)| (half * SQRT_2, up))
    .collect();

  kit.place(lathe(&outline, 4), &square, &stone, Shading::Flat);
  kit.within(Frame::at(Vec3::Y * TOP));
  figure(&mut kit, &stone);
  drapery(&mut kit, &stone);
  kit.outside();

  if kit.is_near() {
    // Lichen: flat grey-green crusts where water lies, on the plinth's steps and the
    // cornice.
    let mut chance = Chance::new(SEED, 0);
    let ledges = [(0.76, 0.2), (0.69, 0.3), (0.645, 1.37), (0.3, TOP)];

    for patch in 0..PATCHES.0 {
      let (half, up) = ledges[patch % ledges.len()];
      let along = chance.about(half);
      let side = chance.below(4);
      let (x, z) = match side {
        0 => (along, half),
        1 => (along, -half),
        2 => (half, along),
        _ => (-half, along),
      };
      let size = PATCHES.1 * chance.between(0.4, 1.0);
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(size, 0.006, size * chance.between(0.6, 1.0)))
        .turned_y(chance.angle())
        .moved(Vec3::new(x * 0.97, up, z * 0.97));

      kit.rock(
        1.0,
        1,
        0.3,
        chance.seed(),
        &frame,
        &Paint::new(LICHEN, Surface::Stone),
      );
    }
  }

  kit.finish()
}
