//! A washing line between two poles.

use world::rng::hash_ints;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::tube;

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::ROPE;

/// Height of the poles, in metres. Same value as in
/// `renderer/interiors/yard/washing.js`: a raised arm's reach.
const POLE: f64 = 2.0;

/// Radius of a pole at its foot and its head, in metres. Same values as in washing.js.
const POLE_RADII: (f64, f64) = (0.06, 0.05);

/// Height of the line at the poles, in metres. Same value as in washing.js (1.82, with
/// the pegs' 4 cm).
const LINE: f64 = 1.86;

/// How far the line sags in the middle, in metres. Same value as in washing.js.
const SAG: f64 = 0.16;

/// Radius of the line, in metres. Same value as in washing.js.
const LINE_RADIUS: f64 = 0.012;

/// How many pieces the line's sag is drawn in up close.
const LINE_PIECES: usize = 10;

/// Spacing of the washing along the line, in metres. Same value as in washing.js.
const SPACING: f64 = 0.75;

/// How far in from each pole the washing starts, in metres. Same value as in
/// washing.js.
const MARGIN: f64 = 0.55;

/// Width of the narrowest piece and how much wider each of the five widths is, in
/// metres. Same values as in washing.js.
const WIDTHS: (f64, f64) = (0.42, 0.06);

/// Length of the shortest piece and how much longer each of the seven lengths is, in
/// metres. Same values as in washing.js.
const LENGTHS: (f64, f64) = (0.5, 0.11);

/// How many widths, lengths and swings a piece may have. Same values as the `% 5`,
/// `% 7` and `% 9` in washing.js; there are as many colours as lengths.
const WIDTH_KINDS: u32 = 5;

/// See [`WIDTH_KINDS`].
const LENGTH_KINDS: u32 = 7;

/// See [`WIDTH_KINDS`].
const SWING_KINDS: u32 = 9;

/// What the line's length is multiplied by to key the hash, so lines of different
/// lengths hang different washing. Same value as the `* 3` in washing.js.
const SPAN_KEY: f64 = 3.0;

/// How far a piece's hem swings out of the line's plane, at most, in metres.
const SWING: f64 = 0.08;

/// How many folds a piece hangs in (the narrowest; wider pieces have one more for
/// each width), and how deep they are at the hem, in metres.
const FOLDS: (f64, f64) = (1.5, 0.025);

/// How a piece's cloth is cut up close: across and down.
const CLOTH_CUTS: (usize, usize) = (16, 6);

/// Width and length of a peg, in metres.
const PEG: (f64, f64) = (0.012, 0.08);

/// Colours of the washing. Same values as `LINEN` in washing.js.
const WASHING: [[u8; 3]; 7] = [
  [0xe9, 0xe4, 0xd6],
  [0xd8, 0xcd, 0xb4],
  [0x8a, 0x3b, 0x34],
  [0x3f, 0x5f, 0x7a],
  [0xe9, 0xe4, 0xd6],
  [0x7a, 0x8a, 0x5a],
  [0xd9, 0xc9, 0xa3],
];

/// Colour of the poles. Same value as in washing.js.
const POLE_COLOR: [u8; 3] = [0x5f, 0x46, 0x30];

/// Mixed into the hash that sizes each piece. Same value as in washing.js.
const SALT: i32 = 881;

/// Half the depth the line blocks a walker with, in metres: as far as the washing
/// swings. (washing.js has 0.12.)
const BLOCKED: f64 = SWING;

/// Height of the line at a place along it, in metres from the middle.
fn line_height(along: f64, span: f64) -> f64 {
  let share = 2.0 * along / span;

  LINE - SAG * (1.0 - share * share)
}

/// Builds a washing line `span` metres long, running along x.
pub(super) fn build(span: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let pole = Paint::new(POLE_COLOR, Surface::Bark);
  let pieces = whole(span / SPACING);

  kit.collide(Collider::rect(0.0, 0.0, span / 2.0, BLOCKED, POLE));

  for side in [-1.0, 1.0] {
    let foot = Vec3::X * (side * (span / 2.0 - POLE_RADII.0));

    if kit.is_horizon() {
      kit.boxed([POLE_RADII.0 * 2.0, POLE, POLE_RADII.0 * 2.0], foot, &pole);
    } else {
      kit.drum(POLE_RADII, POLE, foot, ROUND_SIDES, &pole);
    }
  }

  // The line is drawn at every level: thin as it is, it is as long as the whole.
  {
    let steps = detail.bands(LINE_PIECES);
    let path: Vec<(Vec3, f64)> = (0..=steps)
      .map(|step| {
        let along = (real(step) / real(steps) - 0.5) * (span - POLE_RADII.0 * 2.0);

        (Vec3::new(along, line_height(along, span), 0.0), LINE_RADIUS)
      })
      .collect();

    kit.add(
      // Never fewer than five sides: a three-sided line is thinner seen from above.
      &tube(&path, kit.sides(THIN_SIDES).max(5)),
      &Paint::new(ROPE, Surface::Cloth),
      Shading::Soft,
    );
  }

  for piece in 0..pieces {
    let key = hash_ints(&[
      i32::try_from(piece).unwrap_or(0),
      world::js_number::to_int32(span * SPAN_KEY),
      SALT,
    ]);
    let pick = |count: u32| f64::from(key % count);
    let (wide, long) = (
      WIDTHS.0 + pick(WIDTH_KINDS) * WIDTHS.1,
      LENGTHS.0 + pick(LENGTH_KINDS) * LENGTHS.1,
    );
    let along =
      -span / 2.0 + MARGIN + real(piece) * (span - MARGIN * 2.0) / real(pieces.max(2) - 1);
    let top = Vec3::new(along, line_height(along, span), 0.0);
    let swing = (pick(SWING_KINDS) / f64::from(SWING_KINDS - 1) * 2.0 - 1.0) * SWING;
    let cloth =
      Paint::new(WASHING[whole(pick(LENGTH_KINDS))], Surface::Cloth).blown(Wind::Rising {
        foot: top.y,
        top: top.y - long,
      });
    // Hung from the line by its top edge, falling in soft folds that deepen toward the
    // hem, which the last breeze left swung out of the line's plane.
    // A coarser sheet is cut in fewer pieces across and can show only half as many
    // folds as it has pieces: fewer folds of the same depth, which swing as far.
    let cuts = if kit.is_horizon() { (1, 1) } else { CLOTH_CUTS };
    let folds = (FOLDS.0 + pick(WIDTH_KINDS)).min(real(kit.bands(cuts.0)) / 2.0);

    kit.cloth(
      // On the horizon a piece is one flat sheet.
      cuts,
      |across, down| {
        // Measured from a crest at the sheet's edge, so that a sheet cut in only two
        // pieces a fold still has its crests and hollows at its cuts and stands out of
        // the line's plane as far as a finer one: from a trough at the edge, its cuts
        // would all fall where the folds cross the plane and it would hang flat.
        let ripple = (std::f64::consts::TAU * folds * across).cos() * FOLDS.1 * down;

        top
          + Vec3::new(
            (across - 0.5) * wide,
            -long * down,
            swing * down * down + ripple,
          )
      },
      &cloth,
    );

    if kit.shows(PEG.1) {
      // Two split-wood pegs.
      for side in [-1.0, 1.0] {
        kit.boxed(
          [PEG.0, PEG.1, PEG.0 * 2.0],
          top + Vec3::new(side * wide * 0.4, -PEG.1 * 0.6, -PEG.0),
          &pole,
        );
      }
    }
  }

  kit.finish()
}
