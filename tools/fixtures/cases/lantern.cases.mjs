// @ts-check

import {
  FLICKER, FLICKER_RATES, LANTERN_COLOR, LANTERN_DECAY, LANTERN_FULL, LANTERN_HEIGHT,
  LANTERN_REACH, lanternPlace, lanternStrength,
} from '../../../renderer/lantern-light.js'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn moments and the drawn places, and how many of each are drawn. */
const SEED_MOMENTS = 1101
const SEED_PLACES = 1102
const DRAWN = 300

/** How much the light is needed: not at all, barely, half, fully, and beyond what is asked. */
const NEEDS = [0, -0, 0.001, 0.5, 1, 1.5, -0.25, NaN, Infinity]

/**
 * Moments, in milliseconds: the start, a frame in, where the first wave of the flicker
 * crosses zero and peaks, an hour, a day and a year of play, before the start, and the
 * values that are no time at all.
 */
const MOMENTS = [
  0, -0, 16.7, Math.PI / 0.013, Math.PI / 0.026, 3.6e6, 8.64e7, 3.15e10, -1234.5, 1e300, NaN,
  Infinity, -Infinity,
]

/** A year of play, in milliseconds: drawn moments reach this far. */
const YEAR = 3.15e10

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/lantern-light.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        LANTERN_FULL, LANTERN_COLOR, LANTERN_REACH, LANTERN_DECAY, LANTERN_HEIGHT, FLICKER,
        FLICKER_RATES,
      }),
      groups: {
        lanternPlace: table(lanternPlace, [
          ...EDGE_NUMBERS.map((y) => [1.5, y, -2.5]),
          ...cross([NaN, Infinity, -0], [0, 7.25], [-Infinity, 3]),
          ...seeded(SEED_PLACES, DRAWN, (random) =>
            [between(random, -3000, 3000), between(random, -40, 120), between(random, -900, 900)]),
        ]),
        lanternStrength: covering('lanternStrength', table(lanternStrength, [
          ...cross(NEEDS, MOMENTS),
          ...seeded(SEED_MOMENTS, DRAWN, (random) => [random(), between(random, 0, 6e5)]),
          ...seeded(SEED_MOMENTS + 1, DRAWN, (random) => [random(), between(random, 0, YEAR)]),
        ]), {
          'the flame is brighter than steady': [100, (strength, [need]) =>
            strength > LANTERN_FULL * need],
          'the flame is dimmer than steady': [100, (strength, [need]) =>
            strength < LANTERN_FULL * need],
          'the light is not needed': [10, (strength) => strength === 0 || strength === '-0'],
          'there is no saying how bright': [20, (strength) => strength === 'NaN'],
        }),
      },
    }
  },
}
