// @ts-check

import { bilinearGrid, bilinearWrapped, gridIndex } from '../../../shared/grid.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'
import { mulberry32 } from '../../../shared/rng.mjs'

/** Seeds: one for each grid's contents and one for the drawn sample positions. */
const SEED_FLOAT_FIELD = 501
const SEED_BYTE_FIELD = 502
const SEED_POSITIONS = 503

/** How many drawn positions each group adds to its fixed list. */
const DRAWN = 128

/**
 * Side of the test grids. Five is odd and not a power of two, so a wrong wrap or a
 * swapped axis cannot hide behind symmetry.
 */
const SIZE = 5

/** Heights in the float grid run from below sea level to mountain height, in tiles. */
const FLOAT_LOW = -2
const FLOAT_HIGH = 4

/** A byte holds 256 values. */
const BYTE_VALUES = 256

/**
 * Positions for one axis: on samples, half way and nearly all the way between them, on
 * and beside the wrap seam (the grid is `SIZE` wide), negative, far away, and the three
 * values that are not finite.
 */
const POSITIONS = [
  0, -0, 0.5, 1, 3.25, 4, 4.5, 4.999999999, 5, 5.25, 10, -0.5, -1, -5.5, 1e9 + 0.5,
  2 ** 53, NaN, Infinity, -Infinity,
]

/**
 * Rows of the oblong grid `bilinearGrid` is asked over: the first three rows of each test
 * grid, so it is five across and three down and its axes cannot be taken for each other.
 */
const OBLONG_ROWS = 3

/** How many drawn positions the oblong groups add for each way of wrapping. */
const DRAWN_OBLONG = 40
const SEED_OBLONG = 504

/** Each way a grid's two axes can wrap or stop, as `[across, down]`. */
const WRAPS = [[true, true], [true, false], [false, true], [false, false]]

/**
 * Whole-number positions along an axis of five samples: on it, one and many past either
 * edge, a position that is not whole (which no caller passes), and the values that are
 * not finite.
 */
const INDICES = [
  0, -0, 1, 4, 5, 6, 12, -1, -5, -6, 2 ** 31, -(2 ** 31), 2.5, NaN, Infinity, -Infinity,
]

/**
 * `bilinearWrapped`, `bilinearGrid` and `gridIndex` are covered. `gaussianBlurWrapped` is
 * used by the precompute step alone and calls `Math.exp`, so it has no native port.
 *
 * @type {import('../fixture-source.mjs').FixtureSource}
 */
export default {
  module: 'shared/grid.mjs',
  tracked: true,
  build() {
    const floatRandom = mulberry32(SEED_FLOAT_FIELD)
    const byteRandom = mulberry32(SEED_BYTE_FIELD)
    const float32 = Float32Array.from(
      { length: SIZE * SIZE },
      () => between(floatRandom, FLOAT_LOW, FLOAT_HIGH),
    )
    const uint8 = Uint8Array.from(
      { length: SIZE * SIZE },
      () => Math.floor(byteRandom() * BYTE_VALUES),
    )
    const positions = [
      ...cross(POSITIONS, POSITIONS),
      ...seeded(SEED_POSITIONS, DRAWN, (random) =>
        [between(random, -3 * SIZE, 3 * SIZE), between(random, -3 * SIZE, 3 * SIZE)]),
    ]

    const oblongPositions = cross(WRAPS, [
      ...cross(POSITIONS, POSITIONS),
      ...seeded(SEED_OBLONG, DRAWN_OBLONG, (random) =>
        [between(random, -3 * SIZE, 3 * SIZE), between(random, -3 * OBLONG_ROWS, 3 * OBLONG_ROWS)]),
    ]).map(([wraps, position]) =>
      [.../** @type {boolean[]} */ (wraps), .../** @type {number[]} */ (position)])
    const overOblong = (/** @type {ArrayLike<number>} */ field) =>
      (/** @type {boolean} */ wrapsAcross, /** @type {boolean} */ wrapsDown,
        /** @type {number} */ x, /** @type {number} */ y) => bilinearGrid(
        field,
        { size: SIZE, wraps: wrapsAcross },
        { size: OBLONG_ROWS, wraps: wrapsDown },
        x,
        y,
      )

    return {
      size: SIZE,
      oblongRows: OBLONG_ROWS,
      fields: { float32: encodeValue(float32), uint8: encodeValue(uint8) },
      groups: {
        bilinearWrappedFloat32: table((x, y) => bilinearWrapped(float32, SIZE, x, y), positions),
        bilinearWrappedUint8: table((x, y) => bilinearWrapped(uint8, SIZE, x, y), positions),
        bilinearGridFloat32: table(
          overOblong(float32.subarray(0, SIZE * OBLONG_ROWS)), oblongPositions,
        ),
        bilinearGridUint8: table(
          overOblong(uint8.subarray(0, SIZE * OBLONG_ROWS)), oblongPositions,
        ),
        gridIndex: table(
          (index, size, wraps) => gridIndex(index, { size, wraps }),
          cross(INDICES, [1, SIZE], [true, false]),
        ),
      },
    }
  },
}
