// @ts-check

import { TIDE_REACH, tideAt } from '../../../renderer/tide-height.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn hours, and how many are drawn. */
const SEED_HOURS = 911
const DRAWN = 128

/** The day is swept in steps of this, in hours: a quarter of an hour. */
const STEP = 0.25

/** Hours in a day. */
const DAY = 24

/** Drawn hours run this far either side of the day, in hours. */
const REACH = 100

/**
 * Hours that matter to the rule: high water (half past one, and twelve hours on), low
 * water (half past seven), mean level on the way down and up (half past four, half past
 * ten), a hair either side of high water, and hours outside the day on both sides.
 */
const TURNS = [
  1.5, 13.5, 7.5, 19.5, 4.5, 10.5, 1.4999999999999998, 1.5000000000000002, -22.5, 25.5,
  -3, 48, 1e6 + 1.5, -1e6,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/tide-height.js',
  tracked: true,
  build() {
    return {
      constants: { TIDE_REACH },
      groups: {
        tideAt: table(tideAt, [
          ...Array.from({ length: DAY / STEP + 1 }, (_, index) => [index * STEP]),
          ...TURNS.map((hour) => [hour]),
          ...EDGE_NUMBERS.map((hour) => [hour]),
          ...seeded(SEED_HOURS, DRAWN, (random) => [between(random, -REACH, REACH)]),
        ]),
      },
    }
  },
}
