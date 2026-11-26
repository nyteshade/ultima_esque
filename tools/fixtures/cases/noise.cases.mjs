// @ts-check

import { fbm, smoothstep, valueNoise } from '../../../shared/noise.mjs'
import { between, cross, integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_VALUE = 401
const SEED_FBM = 402
const SEED_STEP = 403

/** How many drawn inputs each group adds to its fixed list. */
const DRAWN = 128

/**
 * Lattice positions for one axis of `valueNoise`: on lattice points, between them, just
 * inside and on the repeat (periods below are 1, 3, 4 and 64), and on the negative side.
 */
const LATTICE = [0, -0, 0.5, 1, 2.75, 3, 3.9999999999999996, 4, 63.5, 64, 64.25, -0.25, -1, -64.5]

/** Lattice periods: 1 (one value everywhere), 3 (not a power of two), 4 and 64. */
const NOISE_PERIODS = [1, 3, 4, 64]

/** Noise seeds: zero, the world's (1337), negative, and past signed 32 bits. */
const NOISE_SEEDS = [0, 7, 1337, -3, 2 ** 31 + 9]

/** Map positions for one axis of `fbm`, where 1 is one whole map: seams and beyond. */
const MAP_POSITIONS = [0, 0.1, 0.37, 0.5, 0.999, 1, 1.1, -0.2, 2.5]

/** Octave counts. Zero sums nothing: no noise, and the answer is 0. */
const OCTAVES = [0, 1, 4, 6]

/**
 * `[edge0, edge1, x]` lists for `smoothstep`: below, on, between and above the edges,
 * edges the wrong way round, and edges that coincide (a plain step: 0 below, 1 from the
 * edge up).
 */
const STEPS = [
  [0, 1, -1], [0, 1, 0], [0, 1, 0.25], [0, 1, 0.5], [0, 1, 0.75], [0, 1, 1], [0, 1, 2],
  [0.2, 0.8, 0.5], [0.2, 0.8, 0.2], [0.2, 0.8, 0.8], [1, 0, 0.25], [1, 0, 2], [-4, 4, 1],
  [3, 3, 2], [3, 3, 3], [3, 3, 4], [3, 3, NaN], [-0, 0, 0], [0, -0, -1], [0, 1, NaN],
  [0, 1, Infinity], [0, 1, -Infinity],
  [0, Infinity, 5], [0, 1e-300, 5e-301],
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'shared/noise.mjs',
  tracked: true,
  build() {
    const pick = (/** @type {() => number} */ random, /** @type {number[]} */ list) =>
      list[integerBetween(random, 0, list.length - 1)]

    return {
      groups: {
        valueNoise: table(valueNoise, [
          ...cross(LATTICE, [0, 0.5, 2.75, 64, -0.25], NOISE_PERIODS, [7]),
          ...cross([0.3], [0.6], [4], NOISE_SEEDS),
          ...seeded(SEED_VALUE, DRAWN, (random) => [
            between(random, -130, 130),
            between(random, -130, 130),
            pick(random, NOISE_PERIODS),
            integerBetween(random, -5000, 5000),
          ]),
        ]),
        fbm: table(fbm, [
          ...cross(MAP_POSITIONS, [0, 0.2, 0.999, 1, -0.5], [64], [4], [7]),
          ...cross([0.37], [0.001], [1, 4, 64], OCTAVES, NOISE_SEEDS),
          ...seeded(SEED_FBM, DRAWN, (random) => [
            between(random, -2, 2),
            between(random, -2, 2),
            pick(random, [1, 3, 4, 64]),
            integerBetween(random, 1, 6),
            integerBetween(random, -5000, 5000),
          ]),
        ]),
        smoothstep: table(smoothstep, [
          ...STEPS,
          ...seeded(SEED_STEP, DRAWN, (random) =>
            [between(random, -2, 2), between(random, -2, 2), between(random, -3, 3)]),
        ]),
      },
    }
  },
}
