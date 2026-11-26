// @ts-check

import {
  FARMHANDS_UNTIL, GULLS_UNTIL, outOfDoors, POSTS_UNTIL,
} from '../../../renderer/out-of-doors.js'
import { cross } from '../inputs.mjs'
import { table } from '../table.mjs'

/**
 * How brightly the lamps glow: by day, on and a hair either side of each glow at which
 * someone goes in, full dark, and values no lamp has.
 */
const LAMPS = [
  0, -0, 0.4999999999999999, 0.5, 0.5000000000000001, 0.5999999999999999, 0.6,
  0.6000000000000001, 1.0999999999999999, 1.1, 1.1000000000000003, 1.6, -1, NaN, Infinity,
]

/** How hard it is falling: dry, on and a hair either side of what drives people in, and odd. */
const FALLS = [0, 0.2, 0.49999999999999994, 0.5, 0.5000000000000001, 1, -0.5, NaN]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/out-of-doors.js',
  tracked: true,
  build() {
    return {
      untils: [FARMHANDS_UNTIL, GULLS_UNTIL, POSTS_UNTIL],
      groups: {
        outOfDoors: table(
          outOfDoors,
          cross(LAMPS, FALLS, [FARMHANDS_UNTIL, GULLS_UNTIL, POSTS_UNTIL]),
        ),
      },
    }
  },
}
