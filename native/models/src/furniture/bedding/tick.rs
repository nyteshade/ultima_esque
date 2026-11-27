//! A straw tick: the stuffed linen sack a bed's sleeper lies on.

use std::f64::consts::PI;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};

use super::super::form::{pad, rounded_block};
use super::super::kit::Kit;

/// Height of a tick's seam above its underside, as a share of its thickness: the two
/// sheets of the sack are sewn together half way up its edge.
const SEAM: f64 = 0.45;

/// How sharply a tick's top rounds over to its seam: the power of the fall-off toward
/// each edge. Six keeps the top flat to within a hand of the edge, as a well-stuffed
/// sack is.
const ROUNDING: i32 = 6;

/// Height of the lumps in the stuffing, in metres: straw packs unevenly by a finger.
const LUMP: f64 = 0.012;

/// How many lumps there are across a tick and along it.
const LUMPS: (f64, f64) = (2.5, 5.5);

/// Squares a tick is cut into across and along, up close.
const SQUARES: (usize, usize) = (10, 20);

/// The fewest squares a tick is cut into each way: three, a flat middle between two
/// rounded edges. The rounded edge is what a tick shows from the side at every level,
/// lit as a surface that leans up; a plain slab there showed a wall face a third darker.
const FEWEST_SQUARES: usize = 3;

/// The height of a tick's top over its underside at a place on it, as shares (0–1)
/// across and along: `thickness` metres less its rounding at the edges, its lumps and
/// a hollow `sag` metres deep in the middle where the sleeper lies.
pub(in crate::furniture) fn tick_top(thickness: f64, sag: f64, u: f64, v: f64) -> f64 {
  let edge = |share: f64| 1.0 - (share * 2.0 - 1.0).powi(ROUNDING);
  let lumps = (u * LUMPS.0 * PI).sin() * (v * LUMPS.1 * PI).cos() * LUMP;
  let hollow = (u * PI).sin() * (v * PI).sin() * sag;
  let seam = thickness * SEAM;

  seam + (thickness - seam - hollow + lumps) * edge(u) * edge(v)
}

/// A tick of `paint`, `size` (width, thickness, length) metres, with the middle of its
/// underside at `at`, sagging by `sag` metres in the middle.
pub(in crate::furniture) fn tick(kit: &mut Kit, paint: &Paint, size: [f64; 3], at: Vec3, sag: f64) {
  let [width, thickness, length] = size;
  let columns = kit.detail.bands(SQUARES.0);

  if columns < FEWEST_SQUARES {
    // Too far off for the lumps: a slab of the tick's full thickness whose edge is cut
    // back to the seam, so its sides catch the light as the stuffed one's do.
    kit.solid(
      rounded_block(size, thickness * SEAM, 1).moved(at),
      paint,
      Shading::Round,
    );

    return;
  }

  let place = |u: f64, v: f64| at + Vec3::new((u - 0.5) * width, 0.0, (v - 0.5) * length);
  let shape = pad(
    columns,
    kit.detail.bands(SQUARES.1).max(FEWEST_SQUARES),
    |u, v| place(u, v) + Vec3::Y * tick_top(thickness, sag, u, v),
    place,
  );

  kit.solid(shape, paint, Shading::Round);
}
