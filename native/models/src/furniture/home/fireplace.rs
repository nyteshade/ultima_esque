//! A stone fireplace and the fire in it: what a hearth and a cooking hearth share.

use crate::math::Vec3;
use crate::mesh::{Shading, Surface};
use crate::shape::prism;

use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, soot, stone};
use super::super::piece_extent::HEARTH_DEPTH;
use super::fire_bed::fire_bed;

/// Thickness of the hearthstone on the floor, in metres.
pub(in crate::furniture) const HEARTHSTONE: f64 = 0.06;

/// Width of each jamb, in metres: a pier of foot-wide stones.
pub(in crate::furniture) const JAMB_WIDTH: f64 = 0.3;

/// How far out from the wall the jambs and the lintel stand, in metres; the hearthstone
/// runs on in front of them to the full depth.
pub(in crate::furniture) const JAMB_DEPTH: f64 = 0.62;

/// Height of the opening under the lintel, in metres: to stoop and tend a pot.
pub(in crate::furniture) const OPENING_HEIGHT: f64 = 1.15;

/// The stones the jambs are laid of: their length and their course height, in metres.
const STONE: (f64, f64) = (0.32, 0.23);

/// Height of the lintel, in metres: one great stone.
const LINTEL_HEIGHT: f64 = 0.26;

/// Thickness of the oak mantel shelf over the lintel, in metres.
const MANTEL: f64 = 0.06;

/// How far the mantel overhangs the lintel in front, in metres.
const MANTEL_OVERHANG: f64 = 0.08;

/// Thickness of the firebox's back, in metres.
pub(in crate::furniture) const FIREBACK: f64 = 0.12;

/// Width of the breast at its top, as a share of the hearth's width: it draws in to the
/// flue. Same proportion as the upper block in
/// `renderer/interiors/furniture/hearth.js` (0.45).
const FLUE_SHARE: f64 = 0.45;

/// How far out from the wall the breast stands, in metres.
const BREAST_DEPTH: f64 = 0.5;

/// Height of the firedogs' bar above the hearthstone, in metres.
pub(in crate::furniture) const DOG_HEIGHT: f64 = 0.13;

/// Half the thickness of the firedogs' iron, in metres: inch-square bar.
const DOG_IRON: f64 = 0.013;

/// Sides of a firedog's bar: forged square stock, at every level.
const DOG_SIDES: usize = 4;

/// Height of the upright at the front of each firedog, in metres: it keeps the logs
/// from rolling out, and carries a spit.
pub(in crate::furniture) const DOG_UPRIGHT: f64 = 0.46;

/// How far each firedog stands from the middle of the fire, as a share of the opening.
pub(in crate::furniture) const DOGS_AT: f64 = 0.27;

/// The seed of the masonry. Any fixed number serves.
const SEED: u32 = 0x68_7274;

/// The width of the opening of a fireplace `width` metres wide.
pub(in crate::furniture) fn opening_of(width: f64) -> f64 {
  (width - JAMB_WIDTH * 2.0).max(JAMB_WIDTH)
}

/// Where the middle of the fire is, north to south, in metres.
pub(in crate::furniture) fn fire_z() -> f64 {
  -HEARTH_DEPTH / 2.0 + FIREBACK + (JAMB_DEPTH - FIREBACK) / 2.0
}

/// A fireplace `width` metres wide against the wall to the north, its breast rising to
/// `height`: a hearthstone, two jambs of coursed stone, a great lintel under an oak
/// mantel, a firebox black with soot, and the breast drawing in to the flue; with split
/// logs burning on a pair of firedogs over a bed of embers and ash.
pub(in crate::furniture) fn fireplace(kit: &mut Kit, width: f64, height: f64) {
  let back = -HEARTH_DEPTH / 2.0;
  let middle_z = back + JAMB_DEPTH / 2.0;
  let opening = opening_of(width);
  let lintel_top = (HEARTHSTONE + OPENING_HEIGHT + LINTEL_HEIGHT).min(height - MANTEL);
  let lintel = lintel_top - HEARTHSTONE - OPENING_HEIGHT;

  kit.worn(&stone(), [width, HEARTHSTONE, HEARTH_DEPTH], Vec3::ZERO);

  for (at, side) in [-1.0, 1.0].into_iter().enumerate() {
    kit.coursed(
      &stone(),
      [(width - opening) / 2.0, OPENING_HEIGHT, JAMB_DEPTH],
      Vec3::new(side * (width + opening) / 4.0, HEARTHSTONE, middle_z),
      STONE,
      SEED + u32::try_from(at).unwrap_or(0),
    );
  }

  kit.block(
    &soot(),
    [opening, OPENING_HEIGHT, FIREBACK],
    Vec3::new(0.0, HEARTHSTONE, back + FIREBACK / 2.0),
  );
  kit.worn(
    &stone().toned(LINTEL_TONE),
    [width, lintel, JAMB_DEPTH],
    Vec3::new(0.0, HEARTHSTONE + OPENING_HEIGHT, middle_z),
  );
  kit.worn(
    &dark_wood(),
    [width, MANTEL, JAMB_DEPTH + MANTEL_OVERHANG],
    Vec3::new(0.0, lintel_top, middle_z + MANTEL_OVERHANG / 2.0),
  );

  let breast_foot = lintel_top + MANTEL;

  if height - breast_foot > MANTEL {
    let (half, rise) = (width / 2.0, height - breast_foot);

    kit.solid(
      prism(
        &[
          (-half, 0.0),
          (half, 0.0),
          (half * FLUE_SHARE, rise),
          (-half * FLUE_SHARE, rise),
        ],
        Vec3::new(0.0, breast_foot, back),
        Vec3::new(0.0, breast_foot, back + BREAST_DEPTH),
        Vec3::Y,
      ),
      // The breast is laid up in courses like the jambs: the renderer draws its joints.
      &stone().on(Surface::Masonry),
      Shading::Flat,
    );
  }

  fire(kit, opening);
}

/// The fire: two firedogs, with split logs across them over a bed of embers and ash.
fn fire(kit: &mut Kit, opening: f64) {
  let back = -HEARTH_DEPTH / 2.0;
  let front = back + JAMB_DEPTH;
  let bar = HEARTHSTONE + DOG_HEIGHT;

  if kit.shows(DOG_HEIGHT) {
    for side in [-1.0, 1.0] {
      let x = side * opening * DOGS_AT;
      let (rear, fore) = (back + FIREBACK + DOG_IRON * 2.0, front - DOG_IRON * 2.0);

      kit.bar(
        &iron(),
        Vec3::new(x, bar - DOG_IRON, rear),
        Vec3::new(x, bar - DOG_IRON, fore),
        DOG_IRON,
        DOG_SIDES,
      );
      kit.bar(
        &iron(),
        Vec3::new(x, HEARTHSTONE, rear + DOG_IRON),
        Vec3::new(x, bar - DOG_IRON, rear + DOG_IRON),
        DOG_IRON,
        DOG_SIDES,
      );
      kit.bar(
        &iron(),
        Vec3::new(x, HEARTHSTONE, fore),
        Vec3::new(x, HEARTHSTONE + DOG_UPRIGHT, fore),
        DOG_IRON,
        DOG_SIDES,
      );
      kit.turned(
        &iron(),
        &[
          (DOG_IRON, 0.0),
          (DOG_IRON * KNOB, DOG_IRON * KNOB),
          (0.0, DOG_IRON * KNOB * 2.0),
        ],
        DOG_SIDES * 2,
        Vec3::new(x, HEARTHSTONE + DOG_UPRIGHT, fore),
      );
    }
  }

  fire_bed(kit, opening);
}

/// How much paler the lintel is than the jambs: one dressed stone among rubble.
const LINTEL_TONE: f64 = 1.08;

/// How much wider than its bar a firedog's knob is.
const KNOB: f64 = 2.0;
