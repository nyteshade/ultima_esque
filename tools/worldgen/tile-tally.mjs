// @ts-check

/**
 * @typedef {object} TileTally
 * @property {(x0: number, y0: number, x1: number, y1: number) => number} count - How
 *   many marked tiles lie in the rectangle of tiles from `(x0, y0)` to `(x1, y1)`, both
 *   corners included. The corners may be anywhere, the map wraps; the rectangle may be
 *   at most the tally's reach wide and high.
 */

/**
 * Counts the marked tiles of a mask in any rectangle at once, from a table of running
 * sums: the sum over a rectangle is four lookups whatever its size, so asking whether a
 * footprint lies clear of water at every tile of the map costs a few reads a tile
 * instead of a read for every tile under the footprint.
 *
 * The table runs `reach` tiles on past the map's east and south edges, read from its
 * west and north, so a rectangle that crosses a seam is counted whole.
 *
 * @param {(i: number) => boolean} marked - Asked of each tile's index.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} reach - The widest and highest rectangle that will be asked, in tiles.
 * @returns {TileTally} The tally.
 */
export function tallyTiles(marked, size, reach) {
  const side = size + reach
  // One more row and column of zeros at the top and left, so no lookup is a special case.
  const stride = side + 1
  const sums = new Int32Array(stride * stride)
  const wrap = (/** @type {number} */ value) => ((value % size) + size) % size

  for (let gy = 0; gy < side; gy++) {
    let row = 0

    for (let gx = 0; gx < side; gx++) {
      row += marked(wrap(gy) * size + wrap(gx)) ? 1 : 0
      sums[(gy + 1) * stride + gx + 1] = sums[gy * stride + gx + 1] + row
    }
  }

  return {
    count(x0, y0, x1, y1) {
      const ax = wrap(x0)
      const ay = wrap(y0)
      const bx = ax + (x1 - x0) + 1
      const by = ay + (y1 - y0) + 1

      if (x1 - x0 >= reach || y1 - y0 >= reach || x1 < x0 || y1 < y0) {
        throw new Error(
          `A rectangle of ${x1 - x0 + 1} by ${y1 - y0 + 1} tiles is beyond the tally's reach `
          + `of ${reach}`,
        )
      }

      return sums[by * stride + bx] - sums[ay * stride + bx]
        - sums[by * stride + ax] + sums[ay * stride + ax]
    },
  }
}
