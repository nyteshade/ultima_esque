// @ts-check

import { repeatFitting, waveNumberFitting } from '../../../renderer/map-repeat.js'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group, and how many each draws. */
const SEED_SPANS = 941
const SEED_WAVES = 942
const DRAWN = 200

/**
 * How far a map runs before it wraps, in meters: Meridian's (512 tiles of 10 m), the
 * made-up worlds' (24 tiles), one that is no whole number, a long one, and ones no map
 * has (nothing, negative, not a number, endless), whose answers are pinned all the same.
 */
const MAPS = [5120, 240, 1000.5, 3840, 81920, 0, -5120, NaN, Infinity]

/**
 * Sizes wanted for one repeat of a pattern, in meters: every size the renderer asks for
 * (floes 140 and 31, small waves 28, the seabed's light 13 and 17, a cell of the water's
 * grid 37.5, the foam's breaks 6.4 / 0.37), one that fits Meridian exactly, ones half way
 * between two whole numbers of repeats, one larger than any map, and ones no pattern has.
 */
const SPANS = [
  140, 31, 28, 13, 17, 37.5, 6.4 / 0.37, 512, 5120 / 36.5, 240 / 1.5, 160, 6000, 1e9,
  0, -31, NaN, Infinity,
]

/**
 * Wave numbers wanted, in radians per meter: the swell's (0.031, 0.024, 0.047), the
 * shore's lapping (0.06, 0.045), one whose wave is far longer than any map, and ones no
 * wave has.
 */
const WAVE_NUMBERS = [0.031, 0.024, 0.047, 0.06, 0.045, 1e-9, 0.5, 0, -0.031, NaN, Infinity]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/map-repeat.js',
  tracked: true,
  build() {
    return {
      groups: {
        repeatFitting: table(repeatFitting, [
          ...cross(SPANS, MAPS),
          ...seeded(SEED_SPANS, DRAWN, (random) =>
            [between(random, 0.5, 400), between(random, 100, 20000)]),
        ]),
        waveNumberFitting: table(waveNumberFitting, [
          ...cross(WAVE_NUMBERS, MAPS),
          ...seeded(SEED_WAVES, DRAWN, (random) =>
            [between(random, 0.0001, 0.2), between(random, 100, 20000)]),
        ]),
      },
    }
  },
}
