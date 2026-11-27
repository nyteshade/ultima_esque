// @ts-check

import { HIGHEST_SEA, isDryGround } from '../../../renderer/dry-ground.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places, and how many are drawn. */
const SEED_PLACES = 4129
const DRAWN = 128

/**
 * Heights of the ground, in tiles, measured from mean sea level: the line the sea reaches
 * on tiles ten meters across (0.04325), on four-meter tiles (0.108125) and on one-meter
 * tiles (0.4325), each with the next double down and up, and ground well above and below.
 */
const HEIGHTS = [
  0, -0, 0.04324999999999999, 0.04325, 0.043250000000000004, 0.10812499999999999, 0.108125,
  0.10812500000000001, 0.43249999999999994, 0.4325, 0.43250000000000005, 0.5, 1, 2, -0.5, -1,
  -2, 0.03, 0.25, 10, 1e6, -1e6,
]

/** Heights of mean sea level, in tiles: Meridian's, a raised sea and a lowered one. */
const SEA_LEVELS = [0, 0.2, -0.2, 0.5, -0.5]

/** Sides of a tile, in meters: Meridian's, a smaller one, a much smaller one and a huge one. */
const TILE_SIZES = [10, 4, 1, 0.5, 100]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/dry-ground.js',
  tracked: true,
  build() {
    return {
      constants: { HIGHEST_SEA },
      groups: {
        isDryGround: table(isDryGround, [
          ...cross(HEIGHTS, SEA_LEVELS, TILE_SIZES),
          ...EDGE_NUMBERS.flatMap((edge) => [
            [edge, 0, 10],
            [0.5, edge, 10],
            [0.5, 0, edge],
          ]),
          ...seeded(SEED_PLACES, DRAWN, (random) => [
            between(random, -2, 2),
            between(random, -1, 1),
            between(random, 0.5, 20),
          ]),
        ]),
      },
    }
  },
}
