// @ts-check

import { easedToward, exponentialRamp, linearRamp } from '../../../renderer/audio/automation.js'
import { covering } from '../coverage.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_EASED = 1221
const SEED_LINEAR = 1222
const SEED_EXPONENTIAL = 1223

/** How many drawn inputs each group adds. */
const DRAWN = 200

/** Levels and frequencies a value eases or ramps between. */
const VALUES = [0, -0, 0.0005, 0.001, 0.14, 0.7, 1, 90, 900, -0.5, NaN, Infinity]

/** Seconds since an easing began: none, a frame, its time constant, long after, never. */
const ELAPSED = [0, 1 / 60, 0.1, 0.4, 3, 1e6, Infinity, NaN]

/** Time constants, in seconds: the soundscape's two, none at all, and ones it never uses. */
const TIME_CONSTANTS = [0.4, 0.1, 0, -0, 1e-9, Infinity, NaN]

/** Shares of a ramp's time: its ends, a hair inside each, the middle and outside it. */
const SHARES = [0, 5e-324, 0.25, 0.5, 0.9999999999999999, 1, 1.5, -0.5, NaN]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/audio/automation.js',
  tracked: true,
  build() {
    return {
      groups: {
        easedToward: covering('easedToward', table(easedToward, [
          ...cross(VALUES.slice(0, 8), [0, 0.7, 500], ELAPSED, TIME_CONSTANTS),
          ...cross([0.3], VALUES, [0.1], [0.4]),
          ...seeded(SEED_EASED, DRAWN, (random) => [
            between(random, -1, 1), between(random, -1, 1), between(random, 0, 4),
            between(random, 0.05, 0.5),
          ]),
        ]), {
          'the value is the target at once': [30, (_, [, , , constant]) =>
            constant === 0 || constant === '-0'],
          'the value has not moved yet': [10, (value, [from, , elapsed, constant]) =>
            elapsed === 0 && constant === 0.4 && value === from],
        }),
        linearRamp: table(linearRamp, [
          ...cross(VALUES, VALUES.slice(0, 8), SHARES),
          ...seeded(SEED_LINEAR, DRAWN, (random) =>
            [between(random, -1, 1), between(random, -1, 1), random()]),
        ]),
        exponentialRamp: covering('exponentialRamp', table(exponentialRamp, [
          ...cross(VALUES, VALUES, SHARES),
          ...seeded(SEED_EXPONENTIAL, DRAWN, (random) =>
            [between(random, 0.0005, 1), between(random, 0.0005, 1), random()]),
          ...seeded(SEED_EXPONENTIAL + 1, DRAWN, (random) =>
            [between(random, 20, 6000), between(random, 20, 6000), random()]),
        ]), {
          'a ramp from zero stays there': [10, (value, [from]) =>
            (from === 0 || from === '-0') && (value === 0 || value === '-0')],
          'a ramp across zero stays where it started': [10, (value, [from, to]) =>
            typeof from === 'number' && typeof to === 'number' && from * to < 0
            && value === from],
          'a ramp falls between its ends': [100, (value, [from, to]) =>
            typeof value === 'number' && value < from && value > to],
        }),
      },
    }
  },
}
