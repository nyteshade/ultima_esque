//! A clump of pale cave mushrooms.

use crate::math::Vec3;
use crate::mesh::{Paint, Surface};

use super::super::kit::Kit;
use super::super::palette::plain;
use super::super::piece::Piece;
use super::super::piece_extent::MUSHROOMS_RADIUS;

/// Colour of the caps and of their light. Same value as `glow` in
/// `renderer/interiors/furniture/mushrooms.js`.
const GLOW: [u8; 3] = [0x8d, 0xff, 0xd0];

/// Strength of the clump's light. Same value as in mushrooms.js.
const LIGHT_POWER: f64 = 3.5;

/// Colour of the stems. Same value as in mushrooms.js.
const STEM: [u8; 3] = [0xd8, 0xd2, 0xc0];

/// How bright the caps are painted beside their colour: a faint glow, not a lamp.
const CAP_GAIN: f64 = 0.7;

/// Each mushroom: metres east and south of the middle, and its cap's radius. The first
/// three are those of mushrooms.js, drawn apart so no cap grows through another and all keep
/// to the clump's room; two small ones are added.
const CAPS: [(f64, f64, f64); 5] = [
  (-0.02, -0.12, 0.17),
  (0.22, 0.14, 0.13),
  (-0.24, 0.12, 0.11),
  (0.2, -0.28, 0.08),
  (-0.26, -0.2, 0.07),
];

/// Height of a mushroom, as a multiple of its cap's radius. Same proportion as in
/// mushrooms.js, drawn down to fit the clump's room.
const TALL: f64 = 2.0;

/// Radius of a stem, as a share of its cap's radius. Same value as in mushrooms.js.
const STEM_SHARE: f64 = 0.22;

/// Sides of a cap up close.
const SIDES: usize = 20;

/// A clump of five pale mushrooms that glow faintly: domed caps with a lip, on stems.
pub(in crate::furniture) fn mushrooms(kit: &mut Kit, _piece: &Piece) {
  let cap_paint = Paint::new(GLOW, Surface::Glow).toned(CAP_GAIN);

  kit.light(GLOW, LIGHT_POWER, [0.0; 2], Vec3::Y * MUSHROOMS_RADIUS);

  for (at, (x, z, radius)) in CAPS.into_iter().enumerate() {
    let height = radius * TALL;

    // From far off only the big ones are worth their triangles.
    if !kit.shows(radius) && at > 0 {
      continue;
    }

    let foot = Vec3::new(x, 0.0, z);

    if !kit.is_stand_in() {
      kit.turned(
        &plain(STEM),
        &[
          (radius * STEM_SHARE * STEM_FOOT, 0.0),
          (radius * STEM_SHARE, height * CAP_OUTLINE[0].1),
        ],
        SIDES / 2,
        foot,
      );
    }

    kit.turned_to(&cap_paint, &CAP_OUTLINE, (radius, height), SIDES, foot);
  }
}

/// A cap's outline as (share of its radius, share of the mushroom's height): the gills
/// underneath, a lip and a dome.
const CAP_OUTLINE: [(f64, f64); 5] = [
  (0.3, 0.62),
  (0.95, 0.58),
  (1.0, 0.66),
  (0.75, 0.88),
  (0.0, 1.0),
];

/// How much wider a stem is at its foot than under its cap.
const STEM_FOOT: f64 = 1.3;
