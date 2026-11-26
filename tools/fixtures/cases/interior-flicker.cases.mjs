// @ts-check

import { flickerLevel } from '../../../renderer/interiors/flicker.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn moments. */
const SEED_MOMENTS = 3131

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/flicker.js',
  tracked: true,
  build() {
    return {
      groups: {
        flickerLevel: table(flickerLevel, [
          ...cross([0, 0.016, 1, 59.5, 3600, 86400.25], [0, 1, 2, 6, 40]),
          ...EDGE_NUMBERS.map((seconds) => [seconds, 1]),
          ...seeded(SEED_MOMENTS, 200, (random) =>
            [between(random, 0, 5000), Math.floor(random() * 12)]),
        ]),
      },
    }
  },
}
