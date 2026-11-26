// @ts-check

import {
  CHOP_FROM, CHOP_RANGE, CLEARER_STRAIGHT_DOWN, DEFAULT_COLOR, DEFAULT_OPACITY, GLANCE_POWER,
  ICE_COLOR, ICE_ROUGHNESS, OPACITY_AT_A_GLANCE, seaRiseAt, seaSurfaceAt, SHEEN, SHEEN_IN_RAIN,
  SKY_SHARE, snappedToGrid, surfaceState, SWELL, SWELL_HEIGHT, SWELL_MOST, swellAt, swellWaves,
  WATER_CELLS,
  WATER_SPAN_MOST, WATER_SPAN_SHARE, waterGrid, WAVE_DRIFT, WAVE_STRENGTH, WAVE_STRENGTH_IN_RAIN,
  WAVE_TILE, waveOffset, waveTile,
} from '../../../renderer/water-surface.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group, and how many each draws. */
const SEED_SWELL = 951
const SEED_RISE = 952
const SEED_OFFSET = 953
const SEED_STATE = 954
const SEED_SURFACE = 955
const DRAWN = 300

/**
 * Maps, as how far each runs west to east and north to south, in meters: Meridian, the
 * made-up world, one that is not square and no whole number, and one wide enough for the
 * drawn surface to reach its widest.
 */
const MAPS = [[5120, 5120], [240, 240], [1000.5, 730], [81920, 40960]]

/** Points across and down a map, in meters: on it, off both sides and far away. */
const POINTS = [0, 37.5, 1280, 5119.9, -50, 1e6 + 0.25]

/** Times, in seconds: the start, a moment later, an hour in and a week in. */
const TIMES = [0, 0.016, 3600.5, 604800]

/** Tides, in meters: mean level, high water and low water. */
const TIDES = [0, 0.14, -0.14]

/**
 * Positions down the map as a share of its depth: the equator, the open sea, either side
 * of where the ice begins (0.07) and of where it is solid (0.015), and the pole.
 */
const SHARES = [0.5, 0.25, 0.08, 0.07, 0.05, 0.03, 0.015, 0.01, 0]

/** Sizes of one repeat of the small waves, west to east and north to south, in meters. */
const WAVE_TILES = [[28, 28], [5120 / 183, 730 / 26]]

/** Rain and wind, 0–1: none, either side of where wave tops break (0.4), and full. */
const WEATHER = [0, 0.2, 0.39, 0.4, 0.41, 0.7, 1]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/water-surface.js',
  tracked: true,
  build() {
    const drawMap = (/** @type {() => number} */ random) => MAPS[Math.floor(random() * MAPS.length)]

    return {
      constants: encodeValue({
        SWELL_HEIGHT, SWELL, SWELL_MOST, WAVE_TILE, WAVE_DRIFT, WATER_SPAN_SHARE,
        WATER_SPAN_MOST, WATER_CELLS,
        CHOP_FROM, CHOP_RANGE, WAVE_STRENGTH, WAVE_STRENGTH_IN_RAIN, SHEEN, SHEEN_IN_RAIN,
        ICE_ROUGHNESS, ICE_COLOR, SKY_SHARE, GLANCE_POWER, CLEARER_STRAIGHT_DOWN,
        OPACITY_AT_A_GLANCE, DEFAULT_COLOR, DEFAULT_OPACITY,
      }),
      groups: {
        waterGrid: table(waterGrid, MAPS),
        snappedToGrid: table(snappedToGrid, cross(
          [0, 18.6, 18.75, 18.9, -18.75, -56.25, 5120, 1e6 + 0.3],
          [37.5, 5120 / 137, 1.5],
        )),
        swellWaves: table(swellWaves, MAPS),
        waveTile: table(waveTile, MAPS.flat().map((side) => [side])),
        swellAt: table(swellAt, [
          ...cross(POINTS, POINTS, TIMES, MAPS).map(([x, z, seconds, map]) =>
            [x, z, seconds, .../** @type {number[]} */ (map)]),
          ...seeded(SEED_SWELL, DRAWN, (random) =>
            [between(random, -6000, 12000), between(random, -6000, 12000),
              between(random, 0, 90000), ...drawMap(random)]),
        ]),
        seaRiseAt: covering('seaRiseAt', table(seaRiseAt, [
          ...cross(POINTS, SHARES, TIMES, TIDES, MAPS).map(([x, share, seconds, tide, map]) => {
            const [width, depth] = /** @type {number[]} */ (map)

            return [x, /** @type {number} */ (share) * depth, seconds, tide, width, depth]
          }),
          ...seeded(SEED_RISE, DRAWN, (random) => {
            const [width, depth] = drawMap(random)

            return [between(random, -6000, 12000), between(random, -2, 2) * depth,
              between(random, 0, 90000), between(random, -0.14, 0.14), width, depth]
          }),
        ]), {
          'the sea is frozen still': [100, (rise) => rise === 0],
          'the sea stands above mean level': [200, (rise) => rise > 0.05],
          'the sea stands below mean level': [200, (rise) => rise < -0.05],
        }),
        // The drawn surface: at corners of its grid, where it is `seaRiseAt`; along the
        // cut of a cell and either side of it; and anywhere at all.
        seaSurfaceAt: covering('seaSurfaceAt', table(seaSurfaceAt, [
          ...cross([0, 1, 37, -3, 137], [0, 0.25, 0.5, 0.75], [0, 0.25, 0.5, 0.75], TIMES, TIDES)
            .map(([cell, east, south, seconds, tide]) => {
              const { across, along } = waterGrid(5120, 5120)

              return [
                (/** @type {number} */ (cell) + /** @type {number} */ (east)) * across,
                (/** @type {number} */ (cell) * 2 + /** @type {number} */ (south)) * along,
                seconds, tide, 5120, 5120,
              ]
            }),
          ...seeded(SEED_SURFACE, DRAWN * 4, (random) => {
            const [width, depth] = drawMap(random)

            return [between(random, -6000, 12000), between(random, -2, 2) * depth,
              between(random, 0, 90000), between(random, -0.14, 0.14), width, depth]
          }),
        ]), {
          'the sea is frozen still': [30, (rise) => rise === 0],
          'the sea stands above mean level': [300, (rise) => rise > 0.05],
          'the sea stands below mean level': [300, (rise) => rise < -0.05],
        }),
        waveOffset: table(waveOffset, [
          ...cross([0, 37.5, -5120, 81920], [0, 600, -37.5], TIMES, WAVE_TILES)
            .map(([x, z, seconds, tile]) => [x, z, seconds, .../** @type {number[]} */ (tile)]),
          ...seeded(SEED_OFFSET, DRAWN, (random) =>
            [between(random, -6000, 12000), between(random, -6000, 12000),
              between(random, 0, 90000), between(random, 20, 40), between(random, 20, 40)]),
        ]),
        surfaceState: table(surfaceState, [
          ...cross(WEATHER, WEATHER),
          ...seeded(SEED_STATE, 60, (random) => [random(), random()]),
        ]),
      },
    }
  },
}
