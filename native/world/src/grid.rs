//! Filtering over a grid of samples. Mirrors `bilinearGrid` and `bilinearWrapped` in
//! `shared/grid.mjs`.
//!
//! `gaussianBlurWrapped` is not ported: only the precompute step uses it, and it calls
//! `Math.exp`, whose last bit is not promised to match between JavaScript and Rust.

use crate::grid_axis::GridAxis;
use crate::js_number::element;
use crate::wrap::wrap_index;

/// Reads one grid value as JavaScript arithmetic sees it: widened to a double, or NaN
/// where the read gives `undefined` (a position that is not a number, or past the end).
fn value_at<T: Copy + Into<f64>>(field: &[T], index: f64) -> f64 {
  element(field, index).map_or(f64::NAN, Into::into)
}

/// Blends the four samples round a position: along the row above, along the row below,
/// then between the two. `blendFour` in grid.mjs.
fn blend_four<T: Copy + Into<f64>>(
  field: &[T],
  columns: [f64; 2],
  rows: [f64; 2],
  fx: f64,
  fy: f64,
) -> f64 {
  let [xa, xb] = columns;
  let [ya, yb] = rows;
  let top = value_at(field, ya + xa) + (value_at(field, ya + xb) - value_at(field, ya + xa)) * fx;
  let bottom =
    value_at(field, yb + xa) + (value_at(field, yb + xb) - value_at(field, yb + xa)) * fx;

  top + (bottom - top) * fy
}

/// Samples a grid with bilinear filtering. Samples sit at whole-number positions; `x`
/// and `y` are in grid cells and may be any real number. The grid may be wider than it
/// is high, and each axis wraps or stops as its [`GridAxis`] says.
///
/// `field` is row-major and holds `across.size * down.size` values. Each value is widened
/// to `f64` before any arithmetic, exactly as JavaScript widens the elements of a
/// `Float32Array` or `Uint8Array`. NaN for a position that is not a number, and for an
/// endless one on an axis that wraps, as in JavaScript.
pub fn bilinear_grid<T: Copy + Into<f64>>(
  field: &[T],
  across: GridAxis,
  down: GridAxis,
  x: f64,
  y: f64,
) -> f64 {
  let stride = f64::from(across.size);
  let px = across.on_axis(x);
  let py = down.on_axis(y);
  let x0 = px.floor();
  let y0 = py.floor();
  let fx = px - x0;
  let fy = py - y0;
  let columns = [across.index(x0), across.index(x0 + 1.0)];
  let rows = [down.index(y0) * stride, down.index(y0 + 1.0) * stride];

  blend_four(field, columns, rows, fx, fy)
}

/// Samples a square grid that wraps on both axes with bilinear filtering:
/// [`bilinear_grid`] for the grids the precompute step works on.
///
/// `field` is row-major and holds `size * size` values. A position that is not finite
/// gives NaN, as it does in JavaScript.
pub fn bilinear_wrapped<T: Copy + Into<f64>>(field: &[T], size: u32, x: f64, y: f64) -> f64 {
  let size = f64::from(size);
  let x0 = x.floor();
  let y0 = y.floor();
  let fx = x - x0;
  let fy = y - y0;
  let columns = [wrap_index(x0, size), wrap_index(x0 + 1.0, size)];
  let rows = [
    wrap_index(y0, size) * size,
    wrap_index(y0 + 1.0, size) * size,
  ];

  blend_four(field, columns, rows, fx, fy)
}
