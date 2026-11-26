// @ts-check

/**
 * Finds the signed distance from the camera to the nearest copy of a point on a map
 * that repeats every `period` tiles.
 *
 * Use this for drawing chunks and props, for camera math and for collision near the edge.
 * It only gives the right answer while the view reaches less than half the map.
 *
 * @param {number} point - The point's coordinate on the map, in tiles.
 * @param {number} camera - The camera's coordinate on the map, in tiles.
 * @param {number} period - The map's size along this axis, in tiles.
 * @returns {number} The signed distance, in tiles, between `-period / 2` and `period / 2`.
 */
export function nearestWrappedDelta(point, camera, period) {
  const forward = (((point - camera) % period) + period) % period

  return forward > period / 2
    ? forward - period
    : forward
}

/**
 * Finds the copy of a point that is nearest a focus, on a map that repeats every `period`.
 *
 * Use this for anything that keeps its own place from frame to frame (a leaf in the air,
 * a puff of dust, a ring on the water) beside a focus that may be handed over wrapped:
 * when the focus crosses the seam and comes back a whole map away, the thing follows it
 * instead of being left a map behind. A point that is already the nearest copy is given
 * back exactly as it is, so nothing drifts by rounding from frame to frame.
 *
 * @param {number} point - The point's coordinate, in any unit. Need not be wrapped.
 * @param {number} focus - The focus's coordinate, in the same unit. Need not be wrapped.
 * @param {number} period - The map's size along this axis, in the same unit.
 * @returns {number} The coordinate of the copy within half a period of the focus. The
 *   point itself, untouched, where the period is not a finite number above zero (a map
 *   that does not repeat has no other copy) and where the point or the focus is not a
 *   finite number (a thing is not moved toward nowhere, or from it).
 */
export function nearestCopy(point, focus, period) {
  const apart = Math.abs(point - focus)

  if (!(period > 0) || !Number.isFinite(period) || !Number.isFinite(apart)
    || apart <= period / 2) {
    return point
  }

  return focus + nearestWrappedDelta(point, focus, period)
}

/**
 * Wraps an integer index into `[0, size)`.
 *
 * @param {number} index - Any integer.
 * @param {number} size - The period.
 * @returns {number} The wrapped index.
 */
export function wrapIndex(index, size) {
  return ((index % size) + size) % size
}

/**
 * Wraps a real coordinate into `[0, size)`, for any period, whole or not.
 *
 * The remainder is taken with `%`, which is exact, so the answer never strays outside
 * the range: taking `Math.floor(value / size)` periods off instead overshoots by a hair
 * when the quotient rounds up to a whole number (`-127.70000000000002` by `0.1`).
 *
 * @param {number} value - Any finite number.
 * @param {number} size - The period. A positive number.
 * @returns {number} The wrapped coordinate, never negative (not even `-0`) and always
 *   below `size`. NaN when `value` is not finite or `size` is not a positive number.
 */
export function wrapCoord(value, size) {
  if (!(size > 0)) {
    return NaN
  }

  const remainder = value % size

  if (remainder < 0) {
    // A remainder a hair below zero plus the period rounds to exactly the period, which
    // is outside the range: the coordinate is the seam itself.
    const lifted = remainder + size

    return lifted >= size ? 0 : lifted
  }

  // The remainder of a negative multiple of the period is `-0`; the map starts at `0`.
  return remainder + 0
}
