// @ts-check

import {
  EARSHOT, FIRE_AHEAD, FIRE_LIGHT, FIRE_LIGHT_COLOR, FIRE_LIGHT_DECAY, FIRE_LIGHT_REACH,
  fireFed, fireFlare, fireHeard, fireLight, firePlace, FLAME_COLOR, flameSize,
} from '../../../renderer/people/campfire-burn.js'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs of each group. */
const SEED_FLARE = 2001
const SEED_FED = 2002
const SEED_LIGHT = 2003
const SEED_PLACE = 2004
const SEED_HEARD = 2005

/** Shares from 0 to 1, their ends, and what no clock or weather gives. */
const SHARES = [0, -0, 0.25, 0.5, 1, 1.5, -0.5, NaN]

/** How a fire may be flaring and how well fed it may be. */
const FLARES = [0.82, 1, 1.18, 0, NaN]
const FED = [0, 0.18, 0.4, 1, NaN]

/** Distances from a fire, in meters: beside it, earshot and a hair either side, and far. */
const AWAY = [0, -0, 1, 7, 13.999999999999998, 14, 14.000000000000002, 30, 1e9]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/people/campfire-burn.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        FIRE_LIGHT, FIRE_LIGHT_COLOR, FIRE_LIGHT_REACH, FIRE_LIGHT_DECAY, FLAME_COLOR, EARSHOT,
        FIRE_AHEAD,
      }),
      groups: {
        fireFlare: table(fireFlare, [
          ...cross([0, -0, 0.5, 1e6 + 0.25, NaN, Infinity], [0, 1, 2, 6, NaN]),
          ...seeded(SEED_FLARE, 150, (random) =>
            [between(random, 0, 3000), integerBetween(random, 0, 6)]),
        ]),
        fireFed: table(fireFed, [
          ...cross(SHARES, SHARES),
          ...seeded(SEED_FED, 60, (random) => [random(), random()]),
        ]),
        fireLight: table(fireLight, [
          ...cross(FLARES, FED),
          ...seeded(SEED_LIGHT, 40, (random) => [between(random, 0.82, 1.18), random()]),
        ]),
        flameSize: table(flameSize, [
          ...cross(FLARES, FED),
          ...seeded(SEED_LIGHT + 10, 40, (random) => [between(random, 0.82, 1.18), random()]),
        ]),
        firePlace: table(firePlace, [
          ...cross([0, -0, 1234.5, NaN], [0, -987.25, Infinity], [0, -0, 1, Math.PI, -2.5, NaN]),
          ...seeded(SEED_PLACE, 100, (random) =>
            [between(random, -3000, 3000), between(random, -3000, 3000), between(random, -7, 7)]),
        ]),
        fireHeard: covering('fireHeard', table(fireHeard, [
          ...AWAY.map((away) => [away]),
          ...EDGE_NUMBERS.map((away) => [away]),
          ...seeded(SEED_HEARD, 60, (random) => [between(random, 0, 20)]),
        ]), {
          'a fire is heard': [30, (heard) => heard > 0 && heard <= 1],
          'a fire is out of earshot': [15, (heard) => heard === 0],
        }),
      },
    }
  },
}
