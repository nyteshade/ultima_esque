// @ts-check

import {
  BOLT_FAR, BOLT_FOOT_BELOW_EYE, BOLT_GAIN, BOLT_NEAR, BOLT_SHOWS_FROM, BOLT_TOP, boltFoot,
  boltGlow, FAR_THUNDER, KINKS, layBolt,
} from '../../../renderer/weather/bolt-path.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn bolts and the drawn places. */
const SEED_BOLTS = 1461
const SEED_FEET = 1462

/**
 * Delays before the thunder, in seconds: the nearest and the farthest lightning gives,
 * the delay that puts a bolt at its farthest with a hair either side, and what lightning
 * never gives.
 */
const DELAYS = [
  0, 0.4, 2, FAR_THUNDER - 1e-12, FAR_THUNDER, FAR_THUNDER + 1e-12, 60, -1, NaN, Infinity,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/bolt-path.js',
  tracked: true,
  build() {
    return {
      constants: {
        BOLT_FAR, BOLT_FOOT_BELOW_EYE, BOLT_GAIN, BOLT_NEAR, BOLT_SHOWS_FROM, BOLT_TOP,
        FAR_THUNDER, KINKS,
      },
      groups: {
        layBolt: covering('layBolt', table(
          (seconds, seed) => layBolt(seconds, mulberry32(seed)),
          [
            ...cross(DELAYS, [1, 2]),
            ...seeded(SEED_BOLTS, 150, (random) =>
              [between(random, 0.4, 3.9), Math.floor(random() * 2 ** 32)]),
          ],
        ), {
          // The fork leaves the trunk at one of five kinks: each must be seen.
          ...Object.fromEntries([3, 4, 5, 6, 7].map((kink) =>
            [`the fork leaves the trunk at kink ${kink}`, [10, (/** @type {any} */ bolt) =>
              [0, 1].every((part) => bolt.fork[0][part] === bolt.trunk[kink][part])]])),
          'the bolt is at its farthest': [5, (bolt) => bolt.away === BOLT_FAR],
          'the bolt is nearer than its farthest': [100, (bolt) => bolt.away < BOLT_FAR],
        }),
        boltFoot: table(
          (away, bearing, x, y, z) => boltFoot(/** @type {any} */ ({ away, bearing }), x, y, z),
          [
            ...cross(
              [BOLT_NEAR, BOLT_FAR], [0, Math.PI / 2, Math.PI, 4.5, 6.283185307179586],
              [0, -1e5, 1e5], [0, 60], [0, 1e5],
            ),
            [NaN, 1, 0, 0, 0], [900, NaN, 0, 0, 0], [900, 1, NaN, Infinity, -Infinity],
            ...seeded(SEED_FEET, 100, (random) => [
              between(random, BOLT_NEAR, BOLT_FAR), random() * Math.PI * 2,
              between(random, -5000, 5000), between(random, 0, 300), between(random, -5000, 5000),
            ]),
          ],
        ),
        boltGlow: covering('boltGlow', table(boltGlow, [
          ...EDGE_NUMBERS, BOLT_SHOWS_FROM, BOLT_SHOWS_FROM + 1e-12, BOLT_SHOWS_FROM - 1e-12, 0.3,
          1 / BOLT_GAIN, 1 / BOLT_GAIN + 1e-12, 0.9,
        ].map((flash) => [flash])), {
          'the bolt shows': [10, (glow) => glow.visible],
          'no bolt shows': [10, (glow) => !glow.visible],
        }),
      },
    }
  },
}
