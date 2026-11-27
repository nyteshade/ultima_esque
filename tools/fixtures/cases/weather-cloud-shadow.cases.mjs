// @ts-check

import {
  cloudShadowLight, cloudShadowOffset, cloudShadowReach, cloudShadowStrength, SHADOW_DARKEST,
  SHADOW_LOST_TO_GRAY, SHADOW_LOWEST_LIGHT, SHADOW_SOFT_EDGE,
} from '../../../renderer/weather/cloud-shadow.js'
import { covering } from '../coverage.mjs'
import { cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn inputs, one per group. */
const SEEDS = { strength: 1431, offset: 1432, light: 1433, reach: 1434 }

/** Shares from 0 to 1, their ends and what is not a number. */
const SHARES = [0, -0, 0.3, 0.55, 1, NaN]

/** How high the light stands: below the land, on it, at the lowest it counts, and overhead. */
const HEIGHTS = [
  -1, -0.2, 0, -0, SHADOW_LOWEST_LIGHT - 1e-12, SHADOW_LOWEST_LIGHT, SHADOW_LOWEST_LIGHT + 1e-12,
  0.7, 1, NaN,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/cloud-shadow.js',
  tracked: true,
  build() {
    return {
      constants: {
        SHADOW_DARKEST, SHADOW_LOST_TO_GRAY, SHADOW_LOWEST_LIGHT, SHADOW_SOFT_EDGE,
      },
      groups: {
        cloudShadowStrength: table(cloudShadowStrength, [
          ...cross(SHARES, SHARES),
          ...seeded(SEEDS.strength, 100, (random) => [random(), random()]),
        ]),
        cloudShadowReach: covering('cloudShadowReach', table(cloudShadowReach, [
          ...cross([0, 0.6, -0.8, NaN], HEIGHTS, [0, -0.5, 0.71]),
          ...seeded(SEEDS.reach, 100, (random) =>
            [random() * 2 - 1, random() * 2 - 1, random() * 2 - 1]),
        ]), {
          'a low light throws no farther than the lowest counted': [40, (_reach, [, y]) =>
            y < SHADOW_LOWEST_LIGHT],
          'a high light throws a short shadow': [40, (_reach, [, y]) =>
            y > SHADOW_LOWEST_LIGHT],
        }),
        cloudShadowOffset: covering('cloudShadowOffset', table(cloudShadowOffset, [
          ...cross([0, 0.6, -0.8, NaN], HEIGHTS, [0, -0.5, 0.71], [520, 300.5, 0, -40, NaN]),
          ...seeded(SEEDS.offset, 100, (random) =>
            [random() * 2 - 1, random() * 2 - 1, random() * 2 - 1, random() * 600]),
        ]), {
          'a point on the shore is shaded from far along the light': [40, (_offset, [, , , above]) =>
            above === 520],
          'a point on a hill is shaded from nearer under its cloud': [40, (_offset, [, , , above]) =>
            above > 0 && above < 520],
        }),
        cloudShadowLight: covering('cloudShadowLight', table(cloudShadowLight, [
          ...[0.25, 0.5, 1].flatMap((edge) => cross(
            [edge],
            [
              0, edge - 1e-9, edge, edge + SHADOW_SOFT_EDGE / 2, edge + SHADOW_SOFT_EDGE - 1e-9,
              edge + SHADOW_SOFT_EDGE, 1, NaN,
            ],
            [0, 0.075, 0.5],
          )),
          ...seeded(SEEDS.light, 200, (random) => [random(), random(), random() * 0.5]),
        ]), {
          'the ground is in the open': [40, (light) => light === 1],
          'the ground is in full shadow': [5, (light, [, , strength]) =>
            strength > 0 && light === 1 - strength],
          'the ground is at a shadow\'s edge': [10, (light, [, , strength]) =>
            light < 1 && light > 1 - strength],
        }),
      },
    }
  },
}
