// @ts-check

import { DETAIL_TILE } from '../../../renderer/terrain/chunk-geometry.js'
import { GROUND_ROUGHNESS } from '../../../renderer/terrain/ground-material.js'
import {
  CAUSTIC_DEPTHS, CAUSTIC_DRIFT, CAUSTIC_LINE, CAUSTIC_SHALLOWS, CAUSTIC_SPANS, CAUSTIC_STRENGTH,
  CAUSTIC_WAYS, causticSpans, DAMP, FOAM_BREAKS, FOAM_COLOR, FOAM_EDGE, FOAM_HEIGHTS, FOAM_SHOWS,
  FOAM_STRENGTH, foamAt, LAP, lapWave,
} from '../../../renderer/terrain/shore.js'
import { GROUND_DETAIL_BASE } from '../../../renderer/textures/noise-textures.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed of the drawn points of a beach, and how many are drawn. */
const SEED_FOAM = 961
const DRAWN = 400

/**
 * Heights of the ground above the drawn surface, in meters: under the water past where
 * the foam is gone, either side of each edge of its fade there (0.01 and 0.055), the
 * water's edge, up the beach through the lap's run, and beyond it.
 */
const DRY = [-1, -0.056, -0.055, -0.03, -0.011, -0.01, -0.005, 0, 0.01, 0.04, 0.1, 0.14, 0.24, 0.3]

/** How far the lap has run, in meters: its least, its middle and its most. */
const LAPS = [LAP.mean - LAP.reach, LAP.mean, LAP.mean + LAP.reach]

/** The ground's grain: its darkest, either side of its mean, and its lightest. */
const GRAINS = [0.69, 0.8, FOAM_BREAKS.mean, 0.92, 1]

/**
 * Maps, as how far each runs west to east and north to south, in meters: Meridian, the
 * made-up world, one that is not square and no whole number, and a very large one.
 */
const MAPS = [[5120, 5120], [240, 240], [1000.5, 730], [81920, 40960]]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/terrain/shore.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        LAP, FOAM_EDGE, FOAM_COLOR, FOAM_STRENGTH, FOAM_BREAKS, DAMP, CAUSTIC_SPANS, CAUSTIC_DRIFT,
        CAUSTIC_WAYS, CAUSTIC_LINE, CAUSTIC_SHALLOWS, CAUSTIC_DEPTHS, CAUSTIC_STRENGTH,
        FOAM_SHOWS, FOAM_HEIGHTS,
        // The ground's grain repeats this often, and is this gray where it has no grain;
        // the foam is broken up by it.
        DETAIL_TILE, GROUND_DETAIL_BASE,
        // How rough the dry ground is to light, by which the native ground is lit.
        GROUND_ROUGHNESS,
      }),
      groups: {
        foamAt: covering('foamAt', table(foamAt, [
          ...cross(DRY, LAPS, GRAINS),
          ...seeded(SEED_FOAM, DRAWN, (random) => [
            between(random, -0.1, 0.3),
            between(random, LAP.mean - LAP.reach, LAP.mean + LAP.reach),
            between(random, 0.69, 1),
          ]),
        ]), {
          'the foam is whole': [50, (foam) => foam === 1],
          'the foam is torn or thin': [150, (foam) => foam > 0 && foam < 1],
          'the sand or the bed is bare': [100, (foam) => foam === 0],
        }),
        lapWave: table(lapWave, MAPS),
        causticSpans: table(causticSpans, MAPS.flat().map((side) => [side])),
      },
    }
  },
}
