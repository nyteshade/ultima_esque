// @ts-check

import {
  beamRows, DOOR_HEIGHT, DOOR_WIDTH, flagGrid, flagstone, glassHeight, roomWalls, sillHeight,
  WALL_THICK, windowRows,
} from '../../../renderer/interiors/room-sizes.js'
import { covering } from '../coverage.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'
import { catching } from '../thrown.mjs'

/** Seeds for the drawn rooms. */
const SEED_DEPTHS = 3101
const SEED_FLAGS = 3102

/**
 * Depths of rooms, in meters: every room in the game, the depths at which one more
 * window just fits and just does not (a window needs 3.7 m and each further one 3.6),
 * rooms too shallow for any, the longest side a place may have, and the numbers that
 * are not depths at all, which are refused.
 */
const DEPTHS = [
  7, 8, 10, 11, 13, 20, 0, -0, -5, 1, 3, 3.6999999999999997, 3.7, 3.7000000000000006, 7.3,
  7.300000000000001, 10.9, 10.900000000000002, 14.5, 40, 1000, NaN, -Infinity, Infinity, 1e300,
  1000.0000000000001,
]

/** Wall heights, in meters: the game's, and each side of where the rules change. */
const HEIGHTS = [
  3.6, 4.2, 4.6, 5.5, 6, 8, 0, -1, 3.3, 4.047619047619047, 4.05, 5.999999999999999,
  6.000000000000001,
  NaN, Infinity, -Infinity,
]

/** Sides that are no length: not finite, and past the longest side a place may have. */
const NO_SIDES = [NaN, Infinity, -Infinity, 1e300, 1000.0000000000001]

/** Widths of rooms, in meters. */
const WIDTHS = [8, 9.5, 11, 14, 15, 18, 22, 0, 1.3, 1.95, 3.25, 2.2, -4]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/room-sizes.js',
  tracked: true,
  build() {
    const depths = [
      ...DEPTHS.map((d) => [d]),
      ...seeded(SEED_DEPTHS, 60, (random) => [between(random, 0, 40)]),
    ]

    return {
      constants: { DOOR_WIDTH, DOOR_HEIGHT, WALL_THICK },
      groups: {
        windowRows: covering('windowRows', table(catching(windowRows), depths), {
          'a room has no windows': [5, (rows) => rows.length === 0],
          'a room has four pairs or more': [5, (rows) => rows.length >= 4],
          'a depth that is no length is refused': [5, (rows) => 'throws' in rows],
        }),
        beamRows: covering('beamRows', table(catching(beamRows), depths), {
          'a room has no beams': [3, (rows) => rows.length === 0],
          'a room has five beams or more': [5, (rows) => rows.length >= 5],
        }),
        sillHeight: table(sillHeight, HEIGHTS.map((h) => [h])),
        glassHeight: table(glassHeight, HEIGHTS.map((h) => [h])),
        flagGrid: table(catching(flagGrid), [
          ...cross(WIDTHS, [7, 10, 0, 1.3, 1.95, 3.25, 20]),
          ...cross(NO_SIDES, [7]), ...cross([7], NO_SIDES),
        ]),
        flagstone: table(catching(flagstone), [
          ...cross([0], [0], NO_SIDES, [10]), ...cross([0], [0], [11], NO_SIDES),
          ...cross([0, 1, 5], [0, 2, 7], [11, 15], [10, 11]),
          ...seeded(SEED_FLAGS, 80, (random) => [
            Math.floor(random() * 17), Math.floor(random() * 15),
            between(random, 2, 22), between(random, 2, 20),
          ]),
        ]),
        roomWalls: table(roomWalls, cross([8, 9.5, 22, 2.2, 0], [7, 20], [3.6, 8, 2.8])),
      },
    }
  },
}
