// @ts-check

import {
  AURORA_FROM_LATITUDE, AURORA_FULL_FROM_LATITUDE, AURORA_SHOWS_FROM, auroraStrength,
  CURTAIN_HEIGHT, CURTAIN_LENGTH, CURTAIN_STRIPS, curtainFold, curtainGlow, curtainPlace,
  CURTAINS, RAY_SLIDE, RAY_STOPS, RAY_TEXELS, rayGlows, RAYS,
} from '../../../renderer/weather/aurora-curtains.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn inputs, one per group. */
const SEEDS = { strength: 1481, fold: 1482, glow: 1483 }

/** Shares from 0 to 1, their ends and what is not a number. */
const SHARES = [0, -0, 0.3, 1, NaN]

/**
 * Latitudes: the equator, the edge of the aurora with a hair either side, where it
 * becomes full with a hair either side, and a pole.
 */
const LATITUDES = [
  0, 0.5, AURORA_FROM_LATITUDE - 1e-12, AURORA_FROM_LATITUDE, AURORA_FROM_LATITUDE + 1e-12, 0.8,
  AURORA_FULL_FROM_LATITUDE - 1e-12, AURORA_FULL_FROM_LATITUDE,
  AURORA_FULL_FROM_LATITUDE + 1e-12, 1, NaN,
]

/** Which curtain: each of them. */
const WHICH = CURTAINS.map((_, index) => index)

/** Where along a curtain each of its folds' corners is, -0.5 to 0.5. */
const ALONG = Array.from({ length: CURTAIN_STRIPS + 1 }, (_, strip) =>
  (strip * (CURTAIN_LENGTH / CURTAIN_STRIPS) - CURTAIN_LENGTH / 2) / CURTAIN_LENGTH)

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/aurora-curtains.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        AURORA_FROM_LATITUDE, AURORA_FULL_FROM_LATITUDE, AURORA_SHOWS_FROM, CURTAIN_HEIGHT,
        CURTAIN_LENGTH, CURTAIN_STRIPS, CURTAINS, RAY_SLIDE, RAY_STOPS, RAY_TEXELS, RAYS,
      }),
      groups: {
        auroraStrength: covering('auroraStrength', table(auroraStrength, [
          ...cross(SHARES, SHARES, LATITUDES, [false, true]),
          ...seeded(SEEDS.strength, 200, (random) =>
            [random() * 0.5, random(), between(random, 0.5, 1), false]),
        ]), {
          'the aurora shows': [100, (strength) => strength > AURORA_SHOWS_FROM],
          'it is as bright as it gets': [3, (strength) => strength === 1],
          'it is never brighter than that': [750, (strength) => !(strength > 1)],
          'it is too far from a pole': [50, (strength, [, , latitude, hidden]) =>
            !hidden && latitude <= AURORA_FROM_LATITUDE && strength === 0],
          'the sky is out of sight': [100, (strength, [, , , hidden]) => hidden && strength === 0],
        }),
        rayGlows: covering('rayGlows', table(rayGlows, [[]]), {
          'a ray is as dim as rays get': [1, (glows) => glows.includes(0.08)],
          'a ray is as bright as rays get': [1, (glows) => glows.includes(1)],
        }),
        curtainFold: table(curtainFold, [
          ...cross(ALONG, WHICH),
          ...cross([NaN, Infinity, -0, 7], WHICH),
          ...seeded(SEEDS.fold, 60, (random) => [random() - 0.5, Math.floor(random() * 3)]),
        ]),
        curtainPlace: table(curtainPlace, WHICH.map((index) => [index])),
        curtainGlow: covering('curtainGlow', table(curtainGlow, [
          ...cross([0, 0.01, 1, 1.2, NaN], [0, 1, 13.7, 86400, -3, NaN, Infinity], WHICH),
          ...seeded(SEEDS.glow, 400, (random) =>
            [random() * 1.2, random() * 3000, Math.floor(random() * 3)]),
        ]), {
          'the curtain glows': [200, (glow) => glow > 0],
          'the swell and shimmer would take it below nothing': [10, (glow, [strength]) =>
            strength > 0 && glow === 0],
        }),
      },
    }
  },
}
