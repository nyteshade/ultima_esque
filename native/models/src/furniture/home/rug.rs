//! A rug: knotted wool with a woven pattern and a fringe.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::{nearest, real, whole};

use super::super::form::woven;
use super::super::kit::Kit;
use super::super::palette::{cloth, mixed};
use super::super::piece::Piece;
use super::super::piece_extent::RUG_THICKNESS;

/// Colour of a rug's border. Same value as the border in
/// `renderer/interiors/furniture/rug.js`.
const BORDER: [u8; 3] = [0xc9, 0xa2, 0x4a];

/// Colour of the undyed wool in the pattern. Same value as the linen in
/// `renderer/interiors/furniture/bed.js`.
const UNDYED: [u8; 3] = [0xe6, 0xdf, 0xcf];

/// How dark the outline colour is beside the rug's own.
const DARK_TONE: f64 = 0.4;

/// How far the fringe hangs out at each end, in metres.
const FRINGE: f64 = 0.05;

/// Width of one tassel of the fringe, in metres.
const TASSEL: f64 = 0.03;

/// The count the tassels' number is scaled by with the quality: with four, half the
/// stock quality makes three quarters of them and double makes half as many again.
const TASSEL_BANDS: usize = 4;

/// How high the body of the pile stands under the woven face, as a share of the rug's
/// thickness: a hair short of it, so the two never share a plane.
const PILE_UNDER: f64 = 0.93;

/// How thick a tassel is, as a share of the rug's thickness.
const TASSEL_THICK: f64 = 0.25;

/// The side of one square of the rug's pattern, in metres, about: a hand-knotted rug
/// shows its drawing in blocks of a few knots, an inch and a half.
const KNOT: f64 = 0.04;

/// How many squares the pattern of a rug is drawn in, up close at the stock quality,
/// at most: enough for a rug of four square metres at [`KNOT`].
const KNOTS: usize = 2400;

/// The colours of the pattern, by number: the rug's own, the border's gold, a dark
/// outline and undyed cream.
const MAIN: usize = 0;

/// See [`MAIN`].
const GOLD: usize = 1;

/// See [`MAIN`].
const DARK: usize = 2;

/// See [`MAIN`].
const CREAM: usize = 3;

/// How many colours the pattern has.
const COLORS: usize = 4;

/// The bands of the pattern from the rug's edge inward, each (how far in from the edge
/// it ends, in metres; which colour it is): a dark guard stripe, the border, a second
/// guard, and then the field.
const BANDS: [(f64, usize); 3] = [(0.05, DARK), (0.19, GOLD), (0.24, DARK)];

/// How far apart the lines of the field's lattice of lozenges are, in metres, and how
/// wide each line is as a share of that.
const LATTICE: (f64, f64) = (0.34, 0.14);

/// The rings of the medallion in the middle, each (how far out from the middle it
/// ends, as a share of half the field's lesser side; which colour it is), measured
/// cornerwise so the rings are diamonds.
const MEDALLION: [(f64, usize); 4] = [(0.22, GOLD), (0.32, DARK), (0.5, CREAM), (0.58, DARK)];

/// How many places across and along a rug its pattern is read at to find the colour
/// it shows as from far off: enough that every band and ring is met several times.
const READINGS: usize = 48;

/// Which colour the pattern of a rug `size` (width, depth) metres has at a place `x`
/// east and `z` south of its middle: guard stripes and a border with a running device,
/// a field latticed with lozenges, and a medallion of diamond rings in the middle.
fn knot(size: (f64, f64), x: f64, z: f64) -> usize {
  let (width, depth) = size;
  let inset = (width / 2.0 - x.abs()).min(depth / 2.0 - z.abs());

  for (ends, band) in BANDS {
    if inset < ends {
      // A running device along the border: cream squares on the gold.
      let along = if width / 2.0 - x.abs() < depth / 2.0 - z.abs() {
        z
      } else {
        x
      };
      let device = band == GOLD && (along / (KNOT * 2.0)).floor().rem_euclid(2.0) < 1.0;

      return if device { CREAM } else { band };
    }
  }

  let field = (width.min(depth) / 2.0 - BANDS[2].0).max(KNOT);
  let cornerwise = (x.abs() + z.abs()) / field;

  for (ends, ring) in MEDALLION {
    if cornerwise < ends {
      return ring;
    }
  }

  let on_line = |along: f64| (along / LATTICE.0).rem_euclid(1.0) < LATTICE.1;

  if on_line(x + z) || on_line(x - z) {
    CREAM
  } else {
    MAIN
  }
}

/// The four paints of a rug whose own colour is `color`, in the pattern's order.
fn paints(color: [u8; 3]) -> [Paint; COLORS] {
  [
    cloth(color),
    cloth(BORDER),
    cloth(color).toned(DARK_TONE),
    cloth(UNDYED),
  ]
}

/// The one paint a rug shows as from too far to read its pattern: its four colours
/// mixed by the share of the rug each covers, read off the pattern itself.
fn seen_from_afar(size: (f64, f64), color: [u8; 3]) -> Paint {
  let mut counts = [0_usize; COLORS];

  for row in 0..READINGS {
    for column in 0..READINGS {
      let x = size.0 * ((real(column) + 0.5) / real(READINGS) - 0.5);
      let z = size.1 * ((real(row) + 0.5) / real(READINGS) - 0.5);

      if let Some(count) = counts.get_mut(knot(size, x, z)) {
        *count += 1;
      }
    }
  }

  let paints = paints(color);
  let mut mean = paints[MAIN];
  let mut read = counts[MAIN];

  for other in [GOLD, DARK, CREAM] {
    read += counts[other];

    if read > 0 {
      mean = mixed(&mean, &paints[other], real(counts[other]) / real(read));
    }
  }

  mean
}

/// A rug `width` by `depth` metres whose own colour is `color`: a body of pile, a
/// woven face (see [`knot`]) up close, and a fringe of tassels at each end. From
/// farther off it is the one colour its pattern mixes to.
pub(in crate::furniture) fn rug(
  kit: &mut Kit,
  piece: &Piece,
  width: f64,
  depth: f64,
  color: [u8; 3],
) {
  let woven_depth = depth - FRINGE * 2.0;
  let size = (width, woven_depth);
  let afar = seen_from_afar(size, color);

  if kit.is_stand_in() || !kit.shows(FRINGE) {
    kit.stand_in(piece, &afar);

    return;
  }

  let near = kit.detail.is_near();
  let face = |u: f64, v: f64| Vec3::new((u - 0.5) * width, RUG_THICKNESS, (v - 0.5) * woven_depth);

  // The same body at every level, so the rug's edge does not change in shape or in
  // colour: what shows at its edge is the dark guard stripe its pattern ends with.
  kit.block(
    &paints(color)[BANDS[0].1],
    [width, RUG_THICKNESS * PILE_UNDER, woven_depth],
    Vec3::ZERO,
  );

  if near {
    let squares = real(kit.detail.count(KNOTS).max(1)).min(width * woven_depth / (KNOT * KNOT));
    let columns = nearest((squares * width / woven_depth).sqrt()).max(1);
    let rows = nearest((squares * woven_depth / width).sqrt()).max(1);
    let sheets = woven(columns, rows, COLORS, face, |u, v| {
      knot(size, (u - 0.5) * width, (v - 0.5) * woven_depth)
    });

    for (sheet, paint) in sheets.into_iter().zip(paints(color)) {
      kit.sheet(sheet, &paint, Shading::Flat);
    }
  } else {
    // Too far to read the pattern: the woven face as one square of its mean colour.
    for sheet in woven(1, 1, 1, face, |_, _| 0) {
      kit.sheet(sheet, &afar, Shading::Flat);
    }
  }

  if kit.shows(TASSEL) {
    // As many tassels as fit a tassel apart, more or fewer with the quality.
    let fitting = real(whole(width / (TASSEL * 2.0)));
    let share = real(kit.detail.bands(TASSEL_BANDS)) / real(TASSEL_BANDS);
    let tassels = nearest(fitting * share).max(1);
    let pitch = width / real(tassels);

    for end in [-1.0, 1.0] {
      for at in 0..tassels {
        let x = -width / 2.0 + pitch * (real(at) + 0.5);

        kit.block(
          &cloth(BORDER),
          [TASSEL, RUG_THICKNESS * TASSEL_THICK, FRINGE],
          Vec3::new(x, 0.0, end * (woven_depth / 2.0 + FRINGE / 2.0)),
        );
      }
    }
  }
}
