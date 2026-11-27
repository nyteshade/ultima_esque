// @ts-check

import {
  DRY_SECONDS, DRYING_HOURS, SOAK_SECONDS, WET_DARKER, WET_SMOOTHER, WORLD_HOUR_SECONDS,
  wetnessAfter,
} from '../../../renderer/terrain/wet-ground.js'
import { covering } from '../coverage.mjs'
import { NO_LENGTHS } from '../frame-lengths.mjs'
import { cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed of the drawn inputs. */
const SEED = 1491

/** How wet the ground is, or how hard it rains: dry, damp, soaked, and what is not a number. */
const SHARES = [0, -0, 0.3, 0.7, 1, NaN]

/** Frame lengths: none, a sixtieth, the longest a frame is taken as, longer, and none at all. */
const LENGTHS = [0, 1 / 60, 1 / 120, 0.1, SOAK_SECONDS, DRY_SECONDS, ...NO_LENGTHS]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/terrain/wet-ground.js',
  tracked: true,
  build() {
    return {
      constants: {
        DRY_SECONDS, DRYING_HOURS, SOAK_SECONDS, WET_DARKER, WET_SMOOTHER, WORLD_HOUR_SECONDS,
      },
      groups: {
        wetnessAfter: covering('wetnessAfter', table(wetnessAfter, [
          ...cross(SHARES, SHARES, LENGTHS),
          ...seeded(SEED, 200, (random) => [random(), random(), random() * 0.1]),
        ]), {
          'rain soaks the ground': [40, (after, [wetness, rain]) =>
            rain > wetness && after > wetness],
          'the ground dries': [40, (after, [wetness, rain]) => rain < wetness && after < wetness],
          'a frame of no length changes nothing': [20, (after, [wetness, , dt]) =>
            !(dt > 0) && after === wetness],
        }),
      },
    }
  },
}
