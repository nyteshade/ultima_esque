// @ts-check

import {
  THUNDER_ATTACK_SECONDS, THUNDER_CLOSE_SECONDS, THUNDER_END_LEVEL, THUNDER_FADE_SECONDS,
  THUNDER_FILTER, THUNDER_FROM, THUNDER_LEVEL, THUNDER_RATE, THUNDER_SECONDS,
  THUNDER_START_RANGE, THUNDER_TO, thunderLevel, thunderPlan,
} from '../../../renderer/audio/thunder-roll.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { EDGE_DRAWS, scriptedDraws } from '../scripted-draws.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn delays and the drawn rolls. */
const SEED_DELAYS = 1231
const SEED_ROLLS = 1232

/** Seconds between a flash and its thunder: overhead, near, far, and before the flash. */
const DELAYS = [0, 0.1, 1, 2.5, 8, 30, -1, -2, ...EDGE_NUMBERS]

/**
 * How much of the weather's sound reaches the listener: all in the open, a fifth under a
 * roof (`SHELTERED_SHARE` in soundscape-levels.js), none under the sea, and the odd.
 */
const SHARES = [1, 0.2, 0, -0, NaN]

/** Loudnesses a roll is asked for. */
const LEVELS = [0.5, 0.25, 0, 1, NaN, Infinity]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/audio/thunder-roll.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        THUNDER_RATE, THUNDER_FILTER, THUNDER_FROM, THUNDER_TO, THUNDER_CLOSE_SECONDS,
        THUNDER_ATTACK_SECONDS, THUNDER_END_LEVEL, THUNDER_FADE_SECONDS, THUNDER_START_RANGE,
        THUNDER_SECONDS, THUNDER_LEVEL,
      }),
      groups: {
        thunderLevel: table(thunderLevel, [
          ...cross(DELAYS, SHARES),
          ...seeded(SEED_DELAYS, 100, (random) =>
            [between(random, 0, 12), SHARES[Math.floor(random() * 3)]]),
        ]),
        thunderPlan: table(
          (level, draws) => {
            const source = scriptedDraws(draws)

            return { plan: thunderPlan(level, source.random), taken: source.taken() }
          },
          [
            ...cross(LEVELS, EDGE_DRAWS.map((draw) => [draw])),
            ...seeded(SEED_ROLLS, 60, (random) => [thunderLevel(random() * 10, 1), [random()]]),
          ],
        ),
      },
    }
  },
}
