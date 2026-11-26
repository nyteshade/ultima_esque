// @ts-check

import {
  LIFE, puffAt, PUFFS, smokeOpacity, THICK,
} from '../../../renderer/interiors/smoke-puffs.js'
import { covering } from '../coverage.mjs'
import { between, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn puffs. */
const SEED_PUFFS = 3141

/** The way the wind blows in the game: `DOWNWIND` in `renderer/weather/cloud-map.js`. */
const DOWNWIND = { x: 0.936, z: 0.351 }

/** A chimney top. */
const CHIMNEY = { x: 12.5, y: 7.9, z: -30.25 }

/**
 * Moments in a puff's life, in seconds, for the first puff of the first chimney: its
 * start, where it has done swelling (a sixth of its life), where it begins to thin (0.7
 * of it), each a hair either side, and its end.
 */
const AGES = [
  0, 1e-9, LIFE / 6 - 1e-9, LIFE / 6, LIFE / 6 + 1e-9, 0.7 * LIFE - 1e-9, 0.7 * LIFE,
  0.7 * LIFE + 1e-9, LIFE - 1e-9, LIFE, LIFE + 1e-9, -1, -LIFE, NaN, Infinity,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/smoke-puffs.js',
  tracked: true,
  build() {
    return {
      constants: { PUFFS, THICK, LIFE },
      groups: {
        smokeOpacity: table(smokeOpacity, [[0], [0.3], [1], [-0], [NaN], [2]]),
        puffAt: covering('puffAt', table(puffAt, [
          ...AGES.flatMap((seconds) => [0, 0.2, 1].map((wind) =>
            [CHIMNEY, 0, 0, seconds, wind, DOWNWIND])),
          ...seeded(SEED_PUFFS, 300, (random) => [
            { x: between(random, -50, 50), y: between(random, 4, 12), z: between(random, -50, 50) },
            Math.floor(random() * 20), Math.floor(random() * PUFFS), between(random, 0, 4000),
            random(), DOWNWIND,
          ]),
        ]), {
          'a puff is still swelling': [30, (_, [, c, puff, seconds]) =>
            ((seconds + c * 1.7) / LIFE + puff / PUFFS) % 1 < 1 / 6],
          'a puff is thinning away': [30, (_, [, c, puff, seconds]) =>
            ((seconds + c * 1.7) / LIFE + puff / PUFFS) % 1 > 0.7],
          'a puff is as small as one is drawn': [2, (result) => result.size === 0.001],
        }),
      },
    }
  },
}
