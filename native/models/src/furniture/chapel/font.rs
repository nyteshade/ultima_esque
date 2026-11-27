//! A stone font.

use std::f64::consts::TAU;

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::lathe;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{stone, water};
use super::super::piece::Piece;

/// Radius of the font's step across its corners, in metres.
const RADIUS: f64 = 0.62;

/// Height of the font to its rim, in metres: 1.0. Fonts of the fourteenth and
/// fifteenth centuries stand 0.95 to 1.1 m, the priest's elbow.
const HEIGHT: f64 = 1.0;

/// The font's outline, each (radius, height) in metres: a step, a moulded base, an
/// eight-sided stem, the flaring underside of the bowl, its upright face and rim, and
/// the basin inside, lined with lead.
const OUTLINE: [(f64, f64); 15] = [
  (RADIUS, 0.0),
  (RADIUS, 0.12),
  (0.4, 0.12),
  (0.4, 0.2),
  (0.26, 0.27),
  (0.22, 0.3),
  (0.22, 0.58),
  (0.27, 0.62),
  (0.44, 0.7),
  (BOWL, 0.72),
  (BOWL, HEIGHT),
  (0.37, HEIGHT),
  (BASIN.0, 0.86),
  (BASIN.1, BASIN.2),
  (0.0, BASIN.2 - 0.01),
];

/// The font's outline from far off: the step, the stem and the bowl, without their
/// mouldings, and the basin as a shallow well down to the water.
const FAR_OUTLINE: [(f64, f64); 9] = [
  (RADIUS, 0.0),
  (RADIUS, 0.12),
  (0.24, 0.12),
  (0.24, 0.62),
  (BOWL, 0.72),
  (BOWL, HEIGHT),
  (BASIN.0, HEIGHT),
  (BASIN.0, WATER),
  (0.0, WATER),
];

/// The smallest of the font's mouldings, in metres: where that cannot be seen the
/// plain outline is built.
const MOULDING: f64 = 0.04;

/// Radius of the bowl across its corners, in metres: a bowl 0.85 m across the flats,
/// as fonts for dipping an infant are.
const BOWL: f64 = 0.46;

/// The basin: its radius half way down, its radius at its floor and the height of its
/// floor, in metres.
const BASIN: (f64, f64, f64) = (0.34, 0.2, 0.78);

/// Sides of a font: eight, for the eighth day, at every level that can show them.
const SIDES: usize = 8;

/// The sunk panel carved on each face of the bowl: its width, height and how far its
/// frame stands proud, in metres.
const PANEL: [f64; 3] = [0.22, 0.2, 0.012];

/// Width of the frame round each panel, in metres.
const PANEL_FRAME: f64 = 0.03;

/// Height of the middle of the bowl's face, in metres.
const FACE_AT: f64 = 0.86;

/// How far up the basin the water stands, in metres above the floor.
const WATER: f64 = 0.93;

/// The room a font takes.
pub(in crate::furniture) fn font_extent() -> Extent {
  Extent::round(RADIUS, HEIGHT)
}

/// An eight-sided stone font on a step: a moulded base, a stem, and a deep bowl with
/// a framed panel on each face, holding water.
pub(in crate::furniture) fn font(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &stone());

    return;
  }

  // Turned so a flat face, not a corner, looks south.
  let squared = Frame::IDENTITY.turned_y(TAU / real(SIDES) / 2.0);

  kit.within(&squared, |kit| {
    let outline: &[(f64, f64)] = if kit.shows(MOULDING) {
      &OUTLINE
    } else {
      &FAR_OUTLINE
    };

    // Eight sides wherever the font is built at all: four would lose a third of the
    // ground it covers.
    kit.solid(lathe(outline, SIDES), &stone(), Shading::Flat);
  });
  if !kit.shows(MOULDING) {
    // The water, level with the floor of the far outline's shallow well.
    kit.turned(
      &water(),
      &[(BASIN.0, 0.0), (BASIN.0, FAR_WATER)],
      SIDES,
      Vec3::Y * (WATER - FAR_WATER / 2.0),
    );

    return;
  }

  kit.turned(
    &water(),
    &[(BASIN.1, 0.0), (BASIN.0, WATER - BASIN.2)],
    SIDES * 2,
    Vec3::Y * BASIN.2,
  );

  if !kit.shows(PANEL[2]) {
    return;
  }

  // The face of the bowl is this far from the axis: an octagon's side, not its corner.
  let face = BOWL * (TAU / real(SIDES) / 2.0).cos();

  for side in 0..SIDES {
    let turned = Frame::IDENTITY
      .moved(Vec3::new(0.0, FACE_AT - PANEL[1] / 2.0, face))
      .turned_y(TAU * real(side) / real(SIDES));

    kit.within(&turned, |kit| {
      for end in [-1.0, 1.0] {
        kit.worn(
          &stone(),
          [PANEL_FRAME, PANEL[1], PANEL[2] * 2.0],
          Vec3::new(end * (PANEL[0] - PANEL_FRAME) / 2.0, 0.0, 0.0),
        );
        kit.worn(
          &stone(),
          [PANEL[0], PANEL_FRAME, PANEL[2] * 2.0],
          Vec3::new(0.0, (PANEL[1] - PANEL_FRAME) * (end + 1.0) / 2.0, 0.0),
        );
      }
    });
  }
}

/// Thickness of the disc of water drawn in the far outline's well, in metres.
const FAR_WATER: f64 = 0.02;
