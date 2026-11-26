// @ts-check

import {
  doorDaylight, firesFed, folkDaylight, isFlame, LAMP_GLOW, ROOM_PANE, smokeFires, STREET_PANE,
  streetLamp, sunPool, tongueShape, tongueSize, windowGlow,
} from '../../../renderer/interiors/place-light.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn moments. */
const SEED_LAMPS = 3151
const SEED_TONGUES = 3152
const SEED_POOLS = 3153

/**
 * Hours of the day: its ends, and where people go to bed and get up (half past midnight
 * to half past one, half past four to half past five), each a hair either side.
 */
const HOURS = [
  0, 0.49999, 0.5, 0.50001, 1, 1.49999, 1.5, 1.50001, 3, 4.49999, 4.5, 4.50001, 5, 5.49999, 5.5,
  5.50001, 12, 18.5, 23.99, 24, NaN,
]

/** How much of something there is, 0–1, with the ends and what lies outside them. */
const SHARES = [0, 0.3, 0.30000000000000004, 0.5, 1, -0, 1.2, NaN]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/place-light.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        LAMP_GLOW,
        STREET_PANE_DAY: STREET_PANE.day,
        STREET_PANE_NIGHT: STREET_PANE.night,
        ROOM_PANE_DAY: ROOM_PANE.day,
        ROOM_PANE_NIGHT: ROOM_PANE.night,
      }),
      groups: {
        firesFed: table(firesFed, cross([true, false], HOURS)),
        folkDaylight: table(folkDaylight, cross(SHARES, SHARES, [true, false])),
        smokeFires: table(smokeFires, HOURS.map((hour) => [hour])),
        isFlame: table(isFlame, [
          ['#ffb066'], ['#ff9a4a'], ['#ffc27a'], ['#ffd67a'], ['#7fe9ff'], ['#8dffd0'], ['#FFb066'],
          ['ff0000'], [''], ['#ff'], ['#f'],
        ]),
        tongueSize: table(tongueSize, [
          [1.6], [5], [6], [7.379999999999999], [7.38], [7.380000000000001], [13], [0], [-3],
          [NaN], [Infinity],
        ]),
        windowGlow: table(windowGlow, cross([true, false], SHARES, HOURS)),
        doorDaylight: table(doorDaylight, cross(SHARES, SHARES)),
        sunPool: covering('sunPool', table(sunPool, [
          ...cross([-1, 1], [-1, -0.2, 0, 0.6, 1], [0, 0.5, 1], SHARES),
          ...seeded(SEED_POOLS, 80, (random) =>
            [random() < 0.5 ? -1 : 1, between(random, -1, 1), random(), random()]),
        ]), {
          'the sun lays a patch on the floor': [40, (glow) => glow > 0],
          'the wall faces away from the sun or the sky is dull': [40, (glow) => glow === 0],
        }),
        // The three below call `Math.sin`.
        streetLamp: table(streetLamp, [
          ...cross([0, 12.5, 4000], [0, 1, 5], [0, 0.5, 1]),
          ...seeded(SEED_LAMPS, 120, (random) =>
            [between(random, 0, 5000), Math.floor(random() * 6), random()]),
        ]),
        tongueShape: table(tongueShape, [
          ...cross([0, 12.5, 4000], [0, 3], [0.36, 1], [0.4, 1]),
          ...seeded(SEED_TONGUES, 120, (random) =>
            [between(random, 0, 5000), Math.floor(random() * 30), random(), random()]),
        ]),
      },
    }
  },
}
