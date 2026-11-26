// @ts-check

import {
  DEFENDED, GATE_WIDTH, merlons, YARD_WALL_THICK, yardWalls,
} from '../../../renderer/interiors/yard-sizes.js'
import { covering } from '../coverage.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'
import { catching } from '../thrown.mjs'

/** Seed for the drawn stretches of wall. */
const SEED_WALLS = 3111

/**
 * Wall heights, in meters: the game's (2, 5, 8, 10) and each side of the height from
 * which a wall is toothed.
 */
const HEIGHTS = [2, 4.999999999999999, 5, 5.000000000000001, 8, 10, NaN]

/**
 * Lengths of wall, in meters: the game's, the lengths at which the count of teeth
 * changes (halves of 1.1), and one too short for more than the fewest.
 */
const LENGTHS = [116, 96, 70, 60, 54.5, 31.5, 1.2, 0, 0.55, 1.65, 2.75, 2.7500000000000004, 3.85]

/** Sides that are no length: not finite, and past the longest side a place may have. */
const NO_SIDES = [NaN, Infinity, -Infinity, 1e300, 1000.0000000000001]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/yard-sizes.js',
  tracked: true,
  build() {
    return {
      constants: { DEFENDED, GATE_WIDTH, YARD_WALL_THICK },
      groups: {
        yardWalls: table(yardWalls, cross([116, 70, 66, 130, 7, 0], [96, 60, 58, 110])),
        merlons: covering('merlons', table(catching(merlons), [
          ...cross(LENGTHS, [1.2], HEIGHTS),
          ...cross([1.2], LENGTHS, HEIGHTS),
          ...cross(NO_SIDES, [1.2], [2, 8]), ...cross([1.2], NO_SIDES, [2, 8]), [1000, 1.2, 8],
          ...seeded(SEED_WALLS, 60, (random) =>
            [between(random, 0, 130), between(random, 0, 130), between(random, 1, 11)]),
        ]), {
          'a low wall has no teeth': [20, (result) => result.offsets?.length === 0],
          'a wall along x is toothed': [20, (result) => result.along && result.offsets?.length > 1],
          'a wall along z is toothed': [20, (result) => !result.along && result.offsets?.length > 1],
          'a short wall has one tooth': [3, (result) => result.offsets?.length === 1],
          'a wall of no length is refused': [20, (result) => 'throws' in result],
        }),
      },
    }
  },
}
