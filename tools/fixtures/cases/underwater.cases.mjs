// @ts-check

import * as THREE from 'three'
import {
  SEA_TINT, UNDERWATER_COLOR, UNDERWATER_HAZE_FROM, UNDERWATER_SIGHT, underwaterHaze,
} from '../../../renderer/underwater.js'
import { encodeValue } from '../encode.mjs'
import { between, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn distances, and how many are drawn. */
const SEED_DISTANCES = 961
const DRAWN = 40

/**
 * How far the camera is from what it looks at, in meters: through the avatar's eyes, the
 * closest a swimmer is seen from (2.5), the three zooms' distances on a wide picture,
 * and far off.
 */
const DISTANCES = [0, 2.5, 21.4, 78.6, 457.2, 1e5]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/underwater.js',
  tracked: true,
  build() {
    const water = new THREE.Color(UNDERWATER_COLOR)

    return {
      constants: encodeValue({
        UNDERWATER_COLOR,
        // The colour in linear light, which is what `main.js` hands the haze.
        underwaterLinear: [water.r, water.g, water.b],
        SEA_TINT,
        UNDERWATER_HAZE_FROM,
        UNDERWATER_SIGHT,
      }),
      groups: {
        underwaterHaze: table(underwaterHaze, [
          ...DISTANCES.map((distance) => [distance]),
          ...seeded(SEED_DISTANCES, DRAWN, (random) => [between(random, 0, 600)]),
        ]),
      },
    }
  },
}
