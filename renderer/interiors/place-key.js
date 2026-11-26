// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { own } from '../../shared/own.mjs'
import { hashInts } from '../../shared/rng.mjs'
import { CLIMATES } from './climate.js'

/**
 * The name of every place that is planned, not generated: the landmark models that open
 * into one, and the buildings inside them. The same names as the keys of `PLANS` in
 * `./plans.js`, which this file does not import so that it loads without the models.
 */
export const PLANNED = Object.freeze([
  'town', 'village', 'keep', 'citadel', 'hall', 'inn', 'barracks', 'cottage', 'sanctum',
  'great-hall', 'throne-hall',
])

/** Which kind of dungeon each landmark model leads down into. */
export const DUNGEONS = Object.freeze({ cave: 'cave', ruins: 'crypt' })

/** Landmark models that open into a place with no seed: every one is the same inside. */
const UNSEEDED = Object.freeze({ shrine: 'sanctum' })

/** What a landmark's place is hashed with to give a dungeon its seed. */
const DUNGEON_SALT = 311

/** What a landmark's place is hashed with to give a settlement its seed. */
const SETTLEMENT_SALT = 733

/** How finely a landmark's place is told apart for its seed: in quarters of a tile. */
const SEED_GRAIN = 4

/** The seed of a planned place whose key names none. */
const DEFAULT_SEED = 1

/**
 * How a whole number is written in a key: its digits, as a template string writes a
 * whole number, so with no sign, no point, no exponent and no leading zero. A key is
 * only ever written from such a number (`hashInts` gives the seeds), and reads back as
 * the text it was written as.
 */
const WHOLE_NUMBER = /^(0|[1-9][0-9]*)$/

/** The largest seed or level a key holds: `hashInts` gives unsigned 32-bit numbers. */
const LARGEST_WHOLE = 2 ** 32 - 1

/** The first level of a dungeon: levels are numbered from 1. */
const FIRST_LEVEL = 1

/**
 * Reads a whole number out of a key.
 *
 * @param {string | undefined} text - The part of the key that should be the number.
 * @returns {number | null} The number, or `null` if the part is missing or is not a
 *   whole number from 0 to `LARGEST_WHOLE` written as `WHOLE_NUMBER` says.
 */
function wholeNumber(text) {
  if (text === undefined || !WHOLE_NUMBER.test(text)) {
    return null
  }

  const number = Number(text)

  return number <= LARGEST_WHOLE ? number : null
}

/**
 * Says which place a landmark opens into.
 *
 * @param {{ model: string, x: number, y: number }} landmark - The landmark: its model's
 *   name and where it stands, in tiles.
 * @param {string} [climate] - The climate it stands in, which a settlement is built for.
 * @returns {string | null} The key of the place, or `null` if it can't be entered. A
 *   dungeon's is `dungeon:<style>:<seed>:<level>`; a settlement's is
 *   `<model>@<seed>@<climate>`; a shrine's is `sanctum`.
 */
export function entryFor(landmark, climate = 'temperate') {
  const dungeon = own(DUNGEONS, landmark.model)
  const tx = Math.round(landmark.x * SEED_GRAIN)
  const ty = Math.round(landmark.y * SEED_GRAIN)

  if (dungeon) {
    return `dungeon:${dungeon}:${hashInts(tx, ty, DUNGEON_SALT)}:1`
  }

  return own(UNSEEDED, landmark.model)
    ?? (PLANNED.includes(landmark.model)
      ? `${landmark.model}@${hashInts(tx, ty, SETTLEMENT_SALT)}@${climate}`
      : null)
}

/**
 * Reads a place's key.
 *
 * @param {string} key - The key, as `entryFor` or a door gives it.
 * @returns {{ dungeon: string, seed: number, level: number }
 *   | { plan: string, seed: number, climate: string | undefined }} For a dungeon its
 *   style, seed and level, from 1. For a planned place its name, its seed (1 if the key
 *   names none) and the climate it is built for, if the key names one.
 * @throws {Error} If the key names no dungeon and no planned place, or names one but a
 *   part of it is not what such a key holds: a style that is no style of dungeon, a
 *   climate that is no climate, a seed or a level that is not a whole number, or a part
 *   too many. A place is never built from a seed that is not a number.
 */
export function readPlaceKey(key) {
  const malformed = () => new Error(`The key "${key}" is not dungeon:<cave|crypt>:<seed>:<level> `
    + 'or <place>[@<seed>[@<climate>]] with whole numbers')
  const byColon = key.split(':')

  if (byColon[0] === 'dungeon') {
    const [, style, seedText, levelText] = byColon
    const seed = wholeNumber(seedText)
    const level = wholeNumber(levelText)

    if (byColon.length !== 4 || !Object.values(DUNGEONS).includes(style)
      || seed === null || level === null || level < FIRST_LEVEL) {
      throw malformed()
    }

    return { dungeon: style, seed, level }
  }

  const byAt = key.split('@')
  const [plan, seedText, climate] = byAt

  if (!PLANNED.includes(plan)) {
    throw new Error(`No plan for a place called "${key}"`)
  }

  const seed = seedText === undefined ? DEFAULT_SEED : wholeNumber(seedText)

  if (seed === null || byAt.length > 3
    || (climate !== undefined && !CLIMATES.includes(/** @type {any} */ (climate)))) {
    throw malformed()
  }

  return { plan, seed, climate }
}
