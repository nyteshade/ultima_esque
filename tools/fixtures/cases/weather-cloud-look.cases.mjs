// @ts-check

import {
  CLOUD_CLEAR_FROM, CLOUD_EDGE_CURVE, CLOUD_EDGE_FALL, CLOUD_HEIGHT, CLOUD_RADIUS,
  CLOUD_SOFT_EDGE, CLOUD_STORM, CLOUD_UNDERSIDE_DARK, CLOUD_UNDERSIDE_FROM,
  CLOUD_UNDERSIDE_FULL, CLOUD_WHITE, cloudEdgeFor, cloudLayerHeight, cloudOpacity,
  cloudRimAlpha, cloudTint, cloudUnderside,
} from '../../../renderer/weather/cloud-look.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn inputs, one per group. */
const SEEDS = { edge: 1421, tint: 1422, opacity: 1423, underside: 1424 }

/** Shares from 0 to 1, their ends, a hair outside, and what is not a number. */
const SHARES = [0, -0, 0.001, 0.2, 0.5, 0.8, 1, 1.5, NaN]

/** How thick cloud must be to show, across what the weather gives. */
const EDGES = [0.25, 0.5, 0.8, 1]

/**
 * @param {number} edge - How thick cloud must be to show.
 * @param {number[]} above - How far above the edge the thicknesses of interest are.
 * @returns {number[]} Thicknesses at, a hair either side of, and between those.
 */
const around = (edge, above) => [
  0, edge - 1e-9, edge,
  ...above.flatMap((by) => [edge + by / 2, edge + by - 1e-9, edge + by, edge + by + 1e-9]),
  1, NaN,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/cloud-look.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        CLOUD_CLEAR_FROM, CLOUD_EDGE_CURVE, CLOUD_EDGE_FALL, CLOUD_HEIGHT, CLOUD_RADIUS,
        CLOUD_SOFT_EDGE, CLOUD_STORM, CLOUD_UNDERSIDE_DARK, CLOUD_UNDERSIDE_FROM,
        CLOUD_UNDERSIDE_FULL, CLOUD_WHITE,
      }),
      groups: {
        cloudLayerHeight: table(cloudLayerHeight, [0, -0, 30, -12.5, 5120, NaN].map(
          (seaHeight) => [seaHeight])),
        cloudEdgeFor: table(cloudEdgeFor, [
          ...[...SHARES, -0.2, Infinity].map((cover) => [cover]),
          ...seeded(SEEDS.edge, 100, (random) => [random()]),
        ]),
        cloudTint: table((gray, light) => cloudTint(gray, light).toArray(), [
          ...cross(SHARES, [0, 0.06, 0.5, 1, NaN]),
          ...seeded(SEEDS.tint, 100, (random) => [random(), random()]),
        ]),
        cloudRimAlpha: covering('cloudRimAlpha', table(cloudRimAlpha, [
          0, -0, 0.25, CLOUD_CLEAR_FROM - 1e-12, CLOUD_CLEAR_FROM, CLOUD_CLEAR_FROM + 1e-12, 1,
          1.0000000000000002, NaN, Infinity, -Infinity,
        ].map((rim) => [rim])), {
          'the disc is solid': [5, (alpha) => alpha === 1],
          'the disc is clear': [4, (alpha) => alpha === 0],
        }),
        cloudOpacity: covering('cloudOpacity', table(cloudOpacity, [
          ...EDGES.flatMap((edge) => cross([edge], around(edge, [CLOUD_SOFT_EDGE]), [0, 0.4, 1])),
          ...seeded(SEEDS.opacity, 200, (random) => [random(), random(), random()]),
        ]), {
          'the sky is clear': [40, (opacity) => opacity === 0],
          'the cloud is solid': [10, (opacity) => opacity === 1],
          'the cloud is thin': [20, (opacity) => opacity > 0 && opacity < 1],
        }),
        cloudUnderside: covering('cloudUnderside', table(cloudUnderside, [
          ...EDGES.flatMap((edge) =>
            cross([edge], around(edge, [CLOUD_UNDERSIDE_FROM, CLOUD_UNDERSIDE_FULL]))),
          ...seeded(SEEDS.underside, 200, (random) => [random(), random()]),
        ]), {
          'the underside is bright': [40, (light) => light === 1],
          'the underside is at its darkest': [5, (light) => light === 1 - CLOUD_UNDERSIDE_DARK],
          'the underside is graying': [20, (light) =>
            light < 1 && light > 1 - CLOUD_UNDERSIDE_DARK],
        }),
      },
    }
  },
}
