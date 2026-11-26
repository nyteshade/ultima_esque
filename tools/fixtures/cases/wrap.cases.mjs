// @ts-check

import {
  nearestCopy, nearestWrappedDelta, wrapCoord, wrapIndex,
} from '../../../shared/wrap.mjs'
import { between, cross, integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_INDEX = 201
const SEED_COORD = 202
const SEED_DELTA = 203

/** How many drawn inputs each group adds to its fixed list. */
const DRAWN = 96

/**
 * Periods to wrap by: 1 (everything wraps to zero), 3 and 12 (not powers of two, so a
 * bit mask would give the wrong answer), 256 (the first Meridian map), 512 (Meridian's
 * width in tiles) and 2048 (its width in vertices).
 */
const PERIODS = [1, 3, 12, 256, 512, 2048]

/** Whole numbers around zero, around each period, and past what 32 bits hold. */
const INDICES = [
  0, -0, 1, -1, 2, -2, 3, -3, 11, 12, 13, -12, -13, 255, 256, 257, -255, -256, -257,
  511, 512, 513, -512, -513, 2047, 2048, 2049, -2048, -2049, 2 ** 31, -(2 ** 31),
  2 ** 32 + 5, 2 ** 53 - 1, -(2 ** 53 - 1), 2.5, -2.5,
]

/**
 * Real coordinates on and beside each seam, a hair either side of zero, and far away.
 * `-1e-20` is a case `wrapCoord` guards against: adding the period rounds to exactly
 * the period, and the answer is the seam, 0.
 */
const COORDS = [
  0, -0, 0.5, -0.25, 1, 2.9999999999999996, 3, 255.75, 255.99999999999997, 256, 256.5,
  511.99999999999994, 512, 512.25, -256, -512, -512.5, 1e-20, -1e-20, 5e-324, -5e-324,
  1e15 + 0.125, -1e15 - 0.125, 2 ** 53, 1e300,
]

/** Periods that are not whole numbers, which only `wrapCoord` can meaningfully take. */
const REAL_PERIODS = [0.1, 2.5, 10]

/**
 * `[value, period]` pairs whose quotient rounds up to a whole number, so that taking
 * `Math.floor(value / size)` periods off overshoots and lands a hair below zero. That is
 * what `wrapCoord` once did; it takes the exact remainder now, and these hold it inside
 * `[0, size)`. No whole-number period showed the fault in a search of every multiple up
 * to 200000 for 3, 5, 6, 7, 10, 12, 100, 300, 512 and 1000.
 */
const WRAP_COORD_ESCAPES = [[-127.70000000000002, 0.1], [-180224.00000000003, 1.1]]

/**
 * Periods `wrapCoord` has no answer for (nothing, negative, not a number, endless), each
 * with an ordinary value: NaN for all but the endless one, which wraps nothing.
 */
const NO_PERIODS = cross([0.5, -0.5, 300], [0, -0, -3, NaN, Infinity, -Infinity])

/** Seed and count of the pairs drawn with a period that is not a whole number. */
const SEED_REAL = 204
const DRAWN_REAL = 400

/** Drawn values reach up to ten to this power times the period, either side of zero. */
const REAL_DECADES = 9

/**
 * `[point, camera, period]` lists for `nearestWrappedDelta`: the cases in
 * `tests/wrap.test.mjs`, exactly half a map away in both directions, a camera that has
 * left the map, and points a hair apart.
 */
const DELTAS = [
  [10, 5, 256], [5, 10, 256], [2, 254, 256], [254, 2, 256], [128, 0, 256], [129, 0, 256],
  [0, 128, 256], [0, 129, 256], [127.99999999999999, 0, 256], [128.00000000000003, 0, 256],
  [2, 254 + 256 * 3, 256], [2, 254 - 256 * 3, 256], [0, 0, 512], [511.75, 0.25, 512],
  [0.25, 511.75, 512], [256, 0, 512], [-256, 0, 512], [0, 256, 512], [-1e-20, 0, 256],
  [1e-20, 0, 256], [0, 1e-20, 256], [-0, 0, 256], [1.5, 0, 3], [1.6, 0, 3], [7, -7, 12],
  [1e15, 0.5, 512], [300, 100, 2048], [1024, 0, 2048], [1025, 0, 2048],
]

/** Seed of the drawn `[point, focus, period]` lists for `nearestCopy`. */
const SEED_COPY = 205

/**
 * Periods `nearestCopy` moves nothing by (a map that does not repeat), each with a point
 * and a focus further apart than any map here is wide, and places that are not places.
 */
const NO_COPIES = [
  ...cross([[9000, 3], [-9000, 3]], [0, -0, -5120, NaN, Infinity, -Infinity])
    .map(([[point, focus], period]) => [point, focus, period]),
  [NaN, 3, 5120], [3, NaN, 5120], [Infinity, 3, 5120], [3, -Infinity, 5120], [NaN, 3, 0],
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'shared/wrap.mjs',
  tracked: true,
  build() {
    const drawPeriod = (/** @type {() => number} */ random) =>
      PERIODS[integerBetween(random, 0, PERIODS.length - 1)]

    return {
      groups: {
        // Every list `nearestWrappedDelta` is given, which holds the points exactly half
        // a map away; a map in meters; and the periods and places that have no copy.
        nearestCopy: table(nearestCopy, [
          ...DELTAS,
          [5118, 3, 5120], [2, 5117, 5120], [2 + 5120 * 7, 5117, 5120], [5119.25, 5121.5, 5120],
          ...NO_COPIES,
          ...seeded(SEED_COPY, DRAWN, (random) => {
            const period = drawPeriod(random)

            return [
              between(random, -2 * period, 2 * period),
              between(random, -2 * period, 2 * period),
              period,
            ]
          }),
        ]),
        wrapIndex: table(wrapIndex, [
          ...cross(INDICES, PERIODS),
          ...seeded(SEED_INDEX, DRAWN, (random) =>
            [integerBetween(random, -10000, 10000), drawPeriod(random)]),
        ]),
        wrapCoord: table(wrapCoord, [
          ...cross(COORDS, [...PERIODS, ...REAL_PERIODS]),
          ...WRAP_COORD_ESCAPES,
          ...NO_PERIODS,
          ...seeded(SEED_REAL, DRAWN_REAL, (random) => {
            const period = [...REAL_PERIODS, 1.1, 7.3][integerBetween(random, 0, 4)]
            const reach = period * 10 ** integerBetween(random, 0, REAL_DECADES)

            return [between(random, -reach, reach), period]
          }),
          ...seeded(SEED_COORD, DRAWN, (random) => {
            const period = drawPeriod(random)

            return [between(random, -3 * period, 3 * period), period]
          }),
        ]),
        nearestWrappedDelta: table(nearestWrappedDelta, [
          ...DELTAS,
          ...seeded(SEED_DELTA, DRAWN, (random) => {
            const period = drawPeriod(random)

            return [
              between(random, -2 * period, 2 * period),
              between(random, -2 * period, 2 * period),
              period,
            ]
          }),
        ]),
      },
    }
  },
}
