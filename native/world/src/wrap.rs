//! Wrapping math for a map that repeats at its edges. Mirrors `shared/wrap.mjs`.
//!
//! All four take and return `f64`, as the JavaScript does, and use the same operations
//! in the same order. Rust's `%` on `f64` is the same truncating remainder as
//! JavaScript's `%`.

/// A nearest copy is never further than the period divided by this: half the map.
/// Mirrors `period / 2` in wrap.mjs.
const HALVES: f64 = 2.0;

/// The signed distance, in tiles, from the camera to the nearest copy of a point on a
/// map that repeats every `period` tiles. Between `-period / 2` and `period / 2`.
///
/// Use it for drawing chunks and props, for camera math and for collision near the edge.
/// It is only right while the view reaches less than half the map.
pub fn nearest_wrapped_delta(point: f64, camera: f64, period: f64) -> f64 {
  let forward = (((point - camera) % period) + period) % period;

  if forward > period / HALVES {
    forward - period
  } else {
    forward
  }
}

/// The copy of a point that is nearest a focus, on a map that repeats every `period`, all
/// three in the same unit. Mirrors `nearestCopy` in wrap.mjs.
///
/// Use it for anything that keeps its own place from frame to frame (a leaf in the air, a
/// puff of dust, a ring on the water) beside a focus that may be handed over wrapped: when
/// the focus crosses the seam and comes back a whole map away, the thing follows it
/// instead of being left a map behind. A point that is already the nearest copy is given
/// back exactly as it is, so nothing drifts by rounding from frame to frame.
///
/// The point itself, untouched, where the period is not a finite number above zero (a map
/// that does not repeat has no other copy) and where the point or the focus is not a
/// finite number (a thing is not moved toward nowhere, or from it).
pub fn nearest_copy(point: f64, focus: f64, period: f64) -> f64 {
  let apart = (point - focus).abs();
  // Written as wrap.mjs writes it, `!(period > 0)`, so that a NaN period moves nothing.
  let repeats = period > 0.0 && period.is_finite();

  if !repeats || !apart.is_finite() || apart <= period / HALVES {
    return point;
  }

  focus + nearest_wrapped_delta(point, focus, period)
}

/// Wraps a whole-number index into `[0, size)`.
pub fn wrap_index(index: f64, size: f64) -> f64 {
  ((index % size) + size) % size
}

/// Wraps a real coordinate into `[0, size)`, for any period, whole or not. Never
/// negative (not even `-0`) and always below `size`.
///
/// The remainder is taken with `%`, which is exact, so the answer never strays outside
/// the range: taking `(value / size).floor()` periods off instead overshoots by a hair
/// when the quotient rounds up to a whole number (`-127.70000000000002` by `0.1`).
///
/// NaN when `value` is not finite or `size` is not a positive number, as in wrap.mjs.
pub fn wrap_coord(value: f64, size: f64) -> f64 {
  // Written as wrap.mjs writes it, `!(size > 0)`, so that a NaN period is refused too.
  if size.is_nan() || size <= 0.0 {
    return f64::NAN;
  }

  let remainder = value % size;

  if remainder < 0.0 {
    // A remainder a hair below zero plus the period rounds to exactly the period, which
    // is outside the range: the coordinate is the seam itself.
    let lifted = remainder + size;

    return if lifted >= size { 0.0 } else { lifted };
  }

  // The remainder of a negative multiple of the period is `-0`; the map starts at `0`.
  remainder + 0.0
}
