// @ts-check

import { abed, withinHours } from '../../../renderer/interiors/hours.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_WITHIN = 921
const SEED_ABED = 922

/** How many drawn inputs each group adds to its fixed list. */
const DRAWN = 128

/** Hours in a day. */
const DAY = 24

/** `abed` is swept through the day in steps of this, in hours. */
const STEP = 0.125

/**
 * Stretches of the day: none given (two ways), an ordinary working day, one that runs
 * past midnight, the whole day, one that starts and ends at the same hour, one the wrong
 * side of the day, endless ones, and ones with a bound that is not a number.
 */
const STRETCHES = [
  undefined, null, [9, 17], [17, 1], [0, 24], [5, 5], [0, 0], [23.5, 0.5], [-3, 30],
  [-Infinity, Infinity], [Infinity, -Infinity], [NaN, 3], [3, NaN], [NaN, NaN], [-0, 0],
]

/**
 * Hours on, just before and just after every bound above, at both ends of the day,
 * outside it, and the values that are not finite.
 */
const HOURS = [
  0, -0, 0.49, 0.5, 0.99, 1, 1.01, 3, 4.99, 5, 5.01, 8.99, 9, 9.01, 12, 16.99, 17, 17.01,
  23.49, 23.5, 23.99, 24, 24.01, -1, -3, 30, 31, NaN, Infinity, -Infinity,
]

/**
 * Hours where `abed` turns: asleep from half past midnight, all asleep an hour later,
 * stirring from half past four, all up at half past five, each with its neighbours.
 */
const BEDTIMES = [
  0.5, 0.49999999999999994, 0.5000000000000001, 1.5, 1.4999999999999998, 1.5000000000000002,
  3, 2.9999999999999996, 4.5, 4.499999999999999, 4.500000000000001, 5.5, 5.499999999999999,
  5.500000000000001, -18.5, 29.5,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/hours.js',
  tracked: true,
  build() {
    return {
      groups: {
        withinHours: table(withinHours, [
          ...cross(HOURS, STRETCHES),
          ...seeded(SEED_WITHIN, DRAWN, (random) => [
            between(random, -2, DAY + 2),
            [between(random, 0, DAY), between(random, 0, DAY)],
          ]),
        ]),
        abed: table(abed, [
          ...Array.from({ length: DAY / STEP + 1 }, (_, index) => [index * STEP]),
          ...BEDTIMES.map((hour) => [hour]),
          ...EDGE_NUMBERS.map((hour) => [hour]),
          ...seeded(SEED_ABED, DRAWN, (random) => [between(random, -1, 7)]),
        ]),
      },
    }
  },
}
