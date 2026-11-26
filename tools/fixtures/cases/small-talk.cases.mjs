// @ts-check

import { smallTalk } from '../../../renderer/interiors/small-talk.js'
import { covering } from '../coverage.mjs'
import { cross, integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn speakers, and how many are drawn. */
const SEED_SPEAKERS = 941
const DRAWN = 200

/** Posts and callings that have lines of their own in small-talk.js. */
const TRADES = [
  'guard', 'innkeeper', 'trader', 'traveller', 'farmhand', 'angler', 'miller', 'lightkeeper',
  'keeper', 'lord',
]

/**
 * Callings with no lines of their own, who talk as anyone does: none given, an empty
 * one, one nobody wrote for, ones that differ from a real one only by case or by a
 * letter outside ASCII, and one given with a space after it.
 */
const NO_LINES = [undefined, '', 'smith', 'Guard', 'ångler', 'lord ']

/**
 * Callings that happen to name something every JavaScript object has. small-talk.js once
 * looked a calling up in a plain object, found that instead of a list of lines, and
 * answered `undefined`. Nobody wrote lines for such a calling: they talk as anyone does.
 */
const INHERITED = [
  'constructor', 'toString', 'valueOf', 'toLocaleString', 'hasOwnProperty', 'isPrototypeOf',
  'propertyIsEnumerable', '__proto__', '__defineGetter__', '__defineSetter__',
  '__lookupGetter__', '__lookupSetter__',
]

/**
 * Numbers that tell one speaker from the next: small ones through every line of the
 * longest list (twelve), negative ones, halves that round to even and to odd, keys as
 * big as a hash, past what a double counts exactly, and the values that are not finite,
 * for which there is no line and the answer is `undefined`.
 */
const SPEAKERS = [
  0, -0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, -1, -7, 0.5, -0.5, 1.5, 2.5, -2.5,
  0.49999999999999994, 2 ** 31, 2 ** 32 - 1, 2 ** 32 + 5, 2 ** 53, 1e21, 1e300, NaN, Infinity,
  -Infinity,
]

/** A shorter list of speakers for the sweep through weather and hour. */
const FEW_SPEAKERS = [0, 1, 2, 3, 7, -5, 2.5, 4096, NaN]

/** Rain or snow falling, 0–1: none, on the 0.3 the rule turns at, and each side of it. */
const FALLS = [0, 0.3, 0.30000000000000004, 1, NaN]

/** Daylight, 0–1: night, a hair under the 0.3 the rule turns at, on it, and full day. */
const DAYS = [0, 0.29999999999999993, 0.3, 1, NaN]

/** Hours: on and each side of the five and the eight that bound early morning. */
const HOURS = [0, 5, 5.000000000000001, 6.5, 7.999999999999999, 8, 12, NaN]

/**
 * @param {number} who - Any number that tells this person from the next.
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @param {number} day - How much daylight there is, 0–1.
 * @param {number} hour - The hour of the day, 0–24.
 * @param {string} [trade] - Their post or calling, if they have one.
 * @returns {string} What `smallTalk` answers for that much of the sky and weather.
 */
function said(who, fall, day, hour, trade) {
  const air = /** @type {any} */ ({ conditions: { fall }, light: { day, hour } })

  return smallTalk(who, air, trade)
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/small-talk.js',
  tracked: true,
  build() {
    const callings = [...TRADES, ...NO_LINES]

    return {
      groups: {
        smallTalk: covering('smallTalk', table(said, [
          ...cross(SPEAKERS, [0], [1], [12], [...TRADES, ...NO_LINES, ...INHERITED]),
          ...cross([3, 4], [1], [0], [6.5], [...TRADES, ...INHERITED]),
          ...cross(FEW_SPEAKERS, FALLS, DAYS, HOURS, [undefined]),
          ...seeded(SEED_SPEAKERS, DRAWN, (random) => [
            integerBetween(random, 0, 2 ** 32 - 1),
            FALLS[integerBetween(random, 0, FALLS.length - 1)],
            DAYS[integerBetween(random, 0, DAYS.length - 1)],
            HOURS[integerBetween(random, 0, HOURS.length - 1)],
            callings[integerBetween(random, 0, callings.length - 1)],
          ]),
        ]), {
          'there is nothing to say': [40, (line) => line === 'undefined'],
          'it is raining': [40, (line) => /weather|rain/.test(line)],
          'it is night': [40, (line) => /abroad|by a fire|Quiet night/.test(line)],
          'it is early': [20, (line) => /up early|Mist on the water/.test(line)],
        }),
      },
    }
  },
}
