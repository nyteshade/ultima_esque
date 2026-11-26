// @ts-check

import { FACING, wallSpot } from '../../../renderer/interiors/wall-spot.js'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn walls. */
const SEED_WALLS = 3121

/** Turns a wall can face: the four the game uses, and some it does not. */
const TURNS = [FACING.south, FACING.east, FACING.north, FACING.west, 0.3, -2, 7, -0, NaN, Infinity]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/wall-spot.js',
  tracked: true,
  build() {
    return {
      constants: { ...FACING },
      groups: {
        wallSpot: table(wallSpot, [
          ...cross([0, -7], [2.05], [3.3, -5.5], TURNS, [0, -0.5], [0, 0.1], [0, 0.27]),
          ...seeded(SEED_WALLS, 120, (random) => [
            between(random, -60, 60), between(random, 0, 9), between(random, -60, 60),
            between(random, -7, 7), between(random, -2, 2), between(random, -2, 2),
            between(random, -1, 1),
          ]),
        ]),
      },
    }
  },
}
