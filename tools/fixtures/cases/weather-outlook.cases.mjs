// @ts-check

import { DRIVEN_IN } from '../../../renderer/weather/outlook.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn falls, and how many are drawn. */
const SEED_FALLS = 4127
const DRAWN = 128

/**
 * The rule as the browser writes it. `outlook.js` exports no function for this: it keeps
 * how hard it is falling in a shared object the atmosphere sets each frame, and the two
 * places that ask whether people are still out write the comparison themselves, as
 * `fall < DRIVEN_IN` — `outOfDoors` in out-of-doors.js and `key-bindings.js`. This is
 * that comparison, with the fall given as an argument as the Rust port takes it.
 *
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @returns {boolean} True while less is falling than drives people in.
 */
const fairEnoughToBeOut = (fall) => fall < DRIVEN_IN

/**
 * How hard it is falling: dry, a shower, on and a hair either side of what drives people
 * in, a downpour, and falls outside the range the rule is given.
 */
const FALLS = [
  0, -0, 0.25, 0.49999999999999994, 0.5, 0.5000000000000001, 0.75, 1, -0.5, -1, 2,
  5e-324, 1e-300,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/outlook.js',
  tracked: true,
  build() {
    return {
      constants: { DRIVEN_IN },
      groups: {
        fairEnoughToBeOut: table(fairEnoughToBeOut, [
          ...FALLS.map((fall) => [fall]),
          ...EDGE_NUMBERS.map((fall) => [fall]),
          ...seeded(SEED_FALLS, DRAWN, (random) => [between(random, 0, 1)]),
        ]),
      },
    }
  },
}
