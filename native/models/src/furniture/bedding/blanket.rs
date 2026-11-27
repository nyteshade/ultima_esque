//! A wool blanket lying rumpled over a bed.

use std::f64::consts::PI;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::real;

use super::super::form::{pad, rounded_block};
use super::super::kit::Kit;

/// Thickness of a blanket, in metres: fulled wool, doubled.
const THICKNESS: f64 = 0.02;

/// Height of a blanket's folds, in metres: a thrown-back cover rucks up by an inch
/// and more.
const FOLD: f64 = 0.028;

/// The two sets of rucks that cross on a blanket, each (how many run across it, how
/// many along it, where the first falls as a share of a ruck, its share of the height):
/// long diagonals one way and shorter ones against them, so no two rucks match.
const RUCKS: [(f64, f64, f64, f64); 2] = [(3.0, 4.0, 0.0, 0.6), (5.0, -2.3, 0.4, 0.4)];

/// How sharply a blanket's top rounds over to where it hangs down the bed's side: the
/// power of the fall-off toward each side edge.
const SHOULDER: i32 = 8;

/// How much higher the turned-back hem at the head end of a blanket lies, in metres:
/// the cover folded double.
const HEM: f64 = 0.025;

/// The share of a blanket's length the turned-back hem takes.
const HEM_SHARE: f64 = 0.14;

/// Squares a blanket is cut into across and along, up close.
const SQUARES: (usize, usize) = (12, 16);

/// The fewest squares a blanket is cut into each way: three, a flat middle between two
/// shoulders. Its rounded shoulders are what it shows from the side at every level, lit
/// as a surface that leans up; a plain box there showed a wall face a third darker.
const FEWEST_SQUARES: usize = 3;

/// A blanket of `paint` over a bed: `size` is its width and its length in metres, `at`
/// the middle of the face it lies on with its head end to the north, `drop` how far it
/// hangs down its sides, and `under` the height of that face over `at` at a place on
/// the blanket, as shares (0–1) across and along: the tick's own shape, so the blanket
/// follows it.
pub(in crate::furniture) fn blanket(
  kit: &mut Kit,
  paint: &Paint,
  size: (f64, f64),
  at: Vec3,
  drop: f64,
  under: impl Fn(f64, f64) -> f64,
) {
  let (width, length) = size;
  let columns = kit.detail.bands(SQUARES.0);

  if columns < FEWEST_SQUARES {
    // From the foot of its hang to the top of its rucks, as the folded one is.
    let height = drop + under(0.5, 0.5) + THICKNESS + FOLD;

    // Its edge cut back like the folded one's shoulder, so its sides catch the light
    // as that does.
    kit.solid(
      rounded_block([width, height, length], height * COARSE_SHOULDER, 1)
        .moved(at - Vec3::Y * drop),
      paint,
      Shading::Round,
    );

    return;
  }

  // The outermost columns are always as narrow as up close, where the blanket rounds
  // over its shoulders; the rest share the middle evenly. Cut evenly in a few columns
  // the shoulders spread across a third of the bed and the blanket narrowed.
  let shoulder = 1.0 / real(SQUARES.0);
  let edge = 1.0 / real(columns);
  let warp = |u: f64| {
    if u <= edge {
      u / edge * shoulder
    } else if u >= 1.0 - edge {
      1.0 - (1.0 - u) / edge * shoulder
    } else {
      shoulder + (u - edge) / (1.0 - edge * 2.0) * (1.0 - shoulder * 2.0)
    }
  };
  let place = |u: f64, v: f64| at + Vec3::new((warp(u) - 0.5) * width, 0.0, (v - 0.5) * length);
  let top = |u: f64, v: f64| {
    let (at_u, u) = (u, warp(u));
    let rucks: f64 = RUCKS
      .iter()
      .map(|&(across, along, first, share)| ((u * across + v * along + first) * PI).sin() * share)
      .sum();
    let hem = if v < HEM_SHARE { HEM } else { 0.0 };
    let lying = under(u, v) + THICKNESS + FOLD + rucks * FOLD * (v * PI).sin() + hem;
    let shoulder = 1.0 - (u * 2.0 - 1.0).powi(SHOULDER);

    place(at_u, v) + Vec3::Y * ((lying + drop) * shoulder.max(LEAST_SHOULDER) - drop)
  };
  let rows = kit.detail.bands(SQUARES.1).max(FEWEST_SQUARES);
  let shape = pad(columns, rows, top, |u, v| place(u, v) - Vec3::Y * drop);

  kit.solid(shape, paint, Shading::Round);
}

/// The least share of its height a blanket keeps at its very edge: the hem's own
/// thickness where it hangs, so the rim of the cloth is never a knife edge.
const LEAST_SHOULDER: f64 = 0.12;

/// How far the edge of the slab that stands in for a blanket from far off is cut back,
/// as a share of its height.
const COARSE_SHOULDER: f64 = 0.45;
