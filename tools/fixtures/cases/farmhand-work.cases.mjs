// @ts-check

import {
  BEAT_APART, FARMHAND_HOSE, farmhandHeading, farmhandLook, HOE, hoeStroke, SMOCKS,
} from '../../../renderer/farmhand-work.js'
import { cross, integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn numbers. */
const SEED_KEYS = 5121

/** How many numbers are drawn. */
const DRAWN = 300

/** 2 to the power 32: a farmhand's number is a whole number below this. */
const KEYS = 2 ** 32

/**
 * Farmhands' own numbers at the edges: the first few, either side of where a signed
 * 32-bit number turns negative, and the last.
 */
const EDGE_KEYS = [
  0, 1, 2, 3, 4, 5, 7, 8, 15, 16, 24, 627, 628, 629, 2 ** 31 - 8, 2 ** 31 - 1, 2 ** 31,
  2 ** 31 + 1, 2 ** 31 + 8, 2 ** 31 + 16, 2 ** 31 + 24, KEYS - 8, KEYS - 1,
]

/** Times of a frame, in seconds: none, ordinary ones, a long session and odd ones. */
const TIMES = [0, 0.016, 0.5, 0.8267, 1, 1.6534, 2.5, 3.3069, 10, 59.99, 3600.25, 86400, -1, NaN]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/farmhand-work.js',
  tracked: true,
  build() {
    const keys = [
      ...EDGE_KEYS.map((key) => [key]),
      ...seeded(SEED_KEYS, DRAWN, (random) => [integerBetween(random, 0, KEYS - 1)]),
    ]

    return {
      groups: {
        farmhandLook: table(farmhandLook, keys),
        farmhandHeading: table(farmhandHeading, keys),
        hoeStroke: table(hoeStroke, cross(TIMES, [0, 1, 2])),
        figures: table(
          () => ({ smocks: SMOCKS, hose: FARMHAND_HOSE, hoe: HOE, beatApart: BEAT_APART }),
          [[]],
        ),
      },
    }
  },
}
