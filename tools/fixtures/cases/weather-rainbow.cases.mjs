// @ts-check

import {
  BOW_BANDS, BOW_EDGE, BOW_INNER, BOW_INNER_DEGREES, BOW_OPACITY, BOW_OUTER,
  BOW_OUTER_DEGREES, BOW_REACH, BOW_RINGS, BOW_SHOWS_FROM, bowColor, bowGlow, bowMiddle,
  bowStrength, SHOWER_LINGERS, showersAfter, SUN_BELOW,
} from '../../../renderer/weather/rainbow-bow.js'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn inputs, one per group. */
const SEEDS = { showers: 1471, strength: 1472, color: 1473, middle: 1474 }

/** Shares from 0 to 1, their ends and what is not a number. */
const SHARES = [0, -0, 0.3, 0.7, 1, NaN]

/** Sunlight under the weather: each kind's, and the edge a bow needs with a hair either side. */
const SUNS = [0.14, 0.28, 0.45 - 1e-12, 0.45, 0.45 + 1e-12, 0.55, 1, NaN]

/** How high the sun stands: below the land, low, at the edge with a hair either side, high. */
const SUN_HEIGHTS = [-0.3, 0, 0.3, SUN_BELOW - 1e-12, SUN_BELOW, SUN_BELOW + 1e-12, 1, NaN]

/** Where across the bow each ring of corners is, and half way between each and the next. */
const ACROSS = Array.from({ length: BOW_RINGS * 2 + 1 }, (_, step) => step / (BOW_RINGS * 2))

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/rainbow-bow.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        BOW_BANDS, BOW_EDGE, BOW_INNER_DEGREES, BOW_OPACITY, BOW_OUTER_DEGREES, BOW_REACH,
        BOW_RINGS, BOW_SHOWS_FROM, SHOWER_LINGERS, SUN_BELOW,
      }),
      groups: {
        edges: table(() => [BOW_INNER, BOW_OUTER], [[]]),
        showersAfter: covering('showersAfter', table(showersAfter, [
          ...cross(SHARES, SHARES, [0, 1 / 60, 1, SHOWER_LINGERS, 1e6, -1, NaN, Infinity]),
          ...seeded(SEEDS.showers, 100, (random) => [random(), random(), random() * 0.1]),
        ]), {
          'rain is falling here': [40, (after, [, fall]) => fall > 0 && after === fall],
          'the last shower is remembered': [40, (after, [, fall]) => after > fall],
        }),
        bowStrength: covering('bowStrength', table(bowStrength, [
          ...cross([0, 0.5, 1 / 1.4, 1, NaN], SUNS, [0, 0.5, 1], SUN_HEIGHTS, [false, true]),
          ...seeded(SEEDS.strength, 200, (random) =>
            [random(), between(random, 0.4, 1), random(), between(random, -0.2, 1), false]),
        ]), {
          'a bow stands in the sky': [100, (strength) => strength > 0],
          'the bow is out of sight': [200, (strength, [, , , , unseen]) =>
            unseen && strength === 0],
          'the sun is too high': [100, (strength, [, , , height, unseen]) =>
            !unseen && height >= SUN_BELOW && strength === 0],
        }),
        bowColor: covering('bowColor', table(bowColor, [
          ...[...ACROSS, -0.2, 1.2, 1e9, NaN, Infinity, -Infinity, -0].map((across) => [across]),
          ...seeded(SEEDS.color, 100, (random) => [random()]),
        ]), {
          'the edge fades to black': [10, (color) => color === `str:${BOW_EDGE}`],
          ...Object.fromEntries(BOW_BANDS.map((band) =>
            [`the band ${band} is seen`, [5, (/** @type {string} */ color) =>
              color === `str:${band}`]])),
        }),
        bowMiddle: table(bowMiddle, [
          [[0, 0, 0], [0, 1, 0]],
          [[-0, 2, 1e5], [0.6, 0, -0.8]],
          [[-1e5, 300, 12.5], [0, -1, 0]],
          [[NaN, Infinity, 0], [0, 0, NaN]],
          ...seeded(SEEDS.middle, 100, (random) => [
            [between(random, -5000, 5000), between(random, 0, 300), between(random, -5000, 5000)],
            [between(random, -1, 1), between(random, -1, 1), between(random, -1, 1)],
          ]),
        ]),
        bowGlow: covering('bowGlow', table(bowGlow, [
          ...EDGE_NUMBERS, BOW_SHOWS_FROM, BOW_SHOWS_FROM + 1e-12, BOW_SHOWS_FROM - 1e-12, 0.4,
          0.9,
        ].map((strength) => [strength])), {
          'the bow shows': [10, (glow) => glow.visible],
          'no bow shows': [10, (glow) => !glow.visible],
        }),
      },
    }
  },
}
