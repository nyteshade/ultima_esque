// @ts-check

import {
  FLOE_EDGES, FLOE_SPANS, floePattern, floeSpans, FLOE_WEIGHTS, ICE_FROM, ICE_FULL, iceCover,
  seaIceAt,
} from '../../../renderer/sea-ice.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_PATTERN = 931
const SEED_POLAR = 932
const SEED_ANYWHERE = 933

/** How many drawn inputs each of those adds. */
const DRAWN_PATTERN = 200
const DRAWN_POLAR = 500
const DRAWN_ANYWHERE = 100

/**
 * Positions in the floe map for one axis, in repeats: on the repeat, a hair inside it,
 * between, negative, far off, and the values that are not finite.
 */
const REPEATS = [
  0, -0, 0.25, 0.5, 0.9999999999999999, 1, 1.5, -0.25, -1, 3.75, 1e6 + 0.1, NaN, Infinity,
]

/**
 * Places in the floe map where its noise runs past what the map can hold, so the value
 * is cut off: the first two at all ice (1), the last two at open water (0). Found by
 * trying every point of a grid 1536 across; about one point in 600 is cut off.
 */
const CUT_OFF = [
  [0.2890625, 0], [0.2962239583333333, 0.004557291666666667],
  [0.64453125, 0.6666666666666666], [0.6458333333333334, 0.66796875],
]

/**
 * How far the map runs from west to east and from pole to pole and back, in meters:
 * Meridian's (512 tiles of 10 m each way), the made-up world's, one that is no whole
 * number and is not square, and ones no map has (nothing, negative, not a number).
 * `loadWorld` refuses a manifest that would give one of those, so no loaded world hands
 * them to the rule; it is a plain function of numbers, though, and its answer for them
 * (not a number) is pinned here all the same.
 */
const MAPS = [
  [5120, 5120], [240, 240], [1000.5, 730], [5120, 0], [0, 5120], [5120, -5120], [NaN, 5120],
  [5120, NaN],
]

/**
 * Positions down the map as a share of its depth. Latitude is 0.86 (`ICE_FROM`) at 0.07
 * and 0.93, and 0.97 (`ICE_FULL`) at 0.015 and 0.985; each has a neighbour either side.
 * Also the equator, both poles, and places off the map on both sides.
 */
const SHARES = [
  0, 0.005, 0.0149, 0.015, 0.0151, 0.04, 0.0699, 0.07, 0.0701, 0.25, 0.5, 0.75, 0.9299,
  0.93, 0.9301, 0.96, 0.9849, 0.985, 0.9851, 0.999, 1, -0.01, -0.5, 1.02, 2.96,
]

/** Positions across the map, in meters: on and between floes, negative and far away. */
const ACROSS = [0, 17.5, 31, 70, 140, 1000.5, -50, 5119.9, 1e7, NaN]

/** Drawn polar points lie within this share of the map's depth of a pole. */
const POLAR_SHARE = 0.075

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/sea-ice.js',
  tracked: true,
  build() {
    const real = MAPS.slice(0, 3)
    const drawMap = (/** @type {() => number} */ random) =>
      real[Math.floor(random() * real.length)]
    const sides = MAPS.flat()

    return {
      constants: encodeValue({ ICE_FROM, ICE_FULL, FLOE_SPANS, FLOE_WEIGHTS, FLOE_EDGES }),
      groups: {
        floePattern: covering('floePattern', table(floePattern, [
          ...cross(REPEATS, REPEATS),
          ...CUT_OFF,
          ...seeded(SEED_PATTERN, DRAWN_PATTERN, (random) =>
            [between(random, -3, 3), between(random, -3, 3)]),
        ]), {
          'the map is cut off at all ice': [2, (map) => map === 1],
          'the map is cut off at open water': [2, (map) => map === 0],
          'the map is between the two': [200, (map) => map > 0 && map < 1],
        }),
        floeSpans: table(floeSpans, [...sides, 81920, Infinity].map((side) => [side])),
        iceCover: table(iceCover, cross(SHARES, sides).map(([share, depth]) =>
          [/** @type {number} */ (share) * /** @type {number} */ (depth), depth])),
        seaIceAt: covering('seaIceAt', table(seaIceAt, [
          ...cross(ACROSS, SHARES, MAPS).map(([x, share, map]) => {
            const [width, depth] = /** @type {number[]} */ (map)

            return [x, /** @type {number} */ (share) * depth, width, depth]
          }),
          ...cross([35], [0, 100, -100, Infinity, NaN], [0, Infinity], [0, Infinity]),
          ...seeded(SEED_POLAR, DRAWN_POLAR, (random) => {
            const [width, depth] = drawMap(random)
            const share = Math.round(between(random, -2, 2)) + between(random, -1, 1) * POLAR_SHARE

            return [between(random, -2000, 8000), share * depth, width, depth]
          }),
          ...seeded(SEED_ANYWHERE, DRAWN_ANYWHERE, (random) => {
            const [width, depth] = drawMap(random)

            return [between(random, -2000, 8000), between(random, -2, 2) * depth, width, depth]
          }),
        ]), {
          'the sea is open': [200, (ice) => ice === 0],
          'the ice is solid': [100, (ice) => ice === 1],
          'a floe ends': [30, (ice) => ice > 0 && ice < 1],
          'the answer is not a number': [10, (ice) => ice === 'NaN'],
        }),
      },
    }
  },
}
