// @ts-check

import {
  CLEAR_NOON_LIGHT, FLASH_LIFT, flashSky,
} from '../../../renderer/weather/flash-light.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn flashes, and how many are drawn. */
const SEED_FLASHES = 941
const DRAWN = 128

/**
 * The sun's light as a share of the sky's at a clear noon: a clear noon's light is this
 * plus the sky's own full share of 1, so taking 1 off gives it back.
 */
const SUN_PER_SKY = CLEAR_NOON_LIGHT - 1

/**
 * The sun's share that on its own makes a clear noon's light, with no sky light at all.
 */
const SUN_ALONE = CLEAR_NOON_LIGHT / SUN_PER_SKY

/** A scratch buffer for reading a double's bits, so the next double up can be found. */
const BITS = new DataView(new ArrayBuffer(8))

/**
 * The next double above a number: the smallest step the number can be raised by.
 *
 * @param {number} value - Any finite number.
 * @returns {number} The next double up.
 */
function nextUp(value) {
  BITS.setFloat64(0, value)

  const bits = BITS.getBigUint64(0)

  BITS.setBigUint64(0, bits + 1n)

  return BITS.getFloat64(0)
}

/**
 * The next double below a number: the smallest step it can be lowered by.
 *
 * @param {number} value - Any finite number.
 * @returns {number} The next double down.
 */
function nextDown(value) {
  BITS.setFloat64(0, value)

  const bits = BITS.getBigUint64(0)

  BITS.setBigUint64(0, bits - 1n)

  return BITS.getFloat64(0)
}

/**
 * How bright the lightning is: not flashing at all, a quarter, half, three quarters, and
 * a full flash.
 */
const FLASHES = [0, 0.25, 0.5, 0.75, 1]

// The light the game is in, as [sunlight, sky light], each a share of a clear noon's.
// These are the figures `renderer/daylight.js` and `renderer/weather/weather.js` give,
// rounded to four places.

/** A clear noon: the sun and the sky each at their full share. */
const CLEAR_NOON = [1, 1]

/**
 * A clear noon as the game lights it, the sky a little above its full share (daylight.js
 * gives 1.0776 at noon): the brightest light the rule is ever asked about.
 */
const BRIGHT_NOON = [1, 1.0776]

/** Half an hour after sunset, clear: the sun nearly gone and the sky still lit. */
const DUSK = [0.1318, 0.4034]

/**
 * Midnight, clear: moonlight and a dark sky. The moon's light is stronger than the sun's
 * at dusk, because the sun is nearly set and the moon is up.
 */
const NIGHT = [0.3178, 0.2706]

/** Noon under a storm: the sun cut to a seventh of its share and the sky to a half. */
const STORM_NOON = [0.14, 0.5927]

/** Noon under cloud: the sun a little over half its share and the sky nearly full. */
const OVERCAST_NOON = [0.55, 0.9698]

/** Every light above, in the order they are listed. */
const LIGHTS = [CLEAR_NOON, BRIGHT_NOON, DUSK, NIGHT, STORM_NOON, OVERCAST_NOON]

/**
 * The light at which a flash adds nothing, reached four ways: the sun and the sky each
 * at their full share; no sun and the sky at a clear noon's light; the sun at the share
 * that alone makes a clear noon's light, with no sky; and the sun at its full share with
 * the sky one double below its own, which lands on a clear noon's light exactly.
 */
const AT_A_CLEAR_NOON = [
  [1, 1],
  [0, CLEAR_NOON_LIGHT],
  [SUN_ALONE, 0],
  [1, nextDown(1)],
]

/**
 * A hair either side of that light, in the same ways: the next double up and the next
 * double down of the sun's share alone, of the sky's share with no sun, and of the sun's
 * full share with the sky at its own.
 */
const BESIDE_A_CLEAR_NOON = [
  [nextUp(SUN_ALONE), 0],
  [nextDown(SUN_ALONE), 0],
  [0, nextUp(CLEAR_NOON_LIGHT)],
  [0, nextDown(CLEAR_NOON_LIGHT)],
  [nextUp(1), 1],
  [nextDown(1), 1],
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/flash-light.js',
  tracked: true,
  build() {
    return {
      constants: { FLASH_LIFT, CLEAR_NOON_LIGHT },
      groups: {
        flashSky: table(flashSky, [
          // Every brightness of flash in every light the game is in.
          ...LIGHTS.flatMap(([sun, sky]) => FLASHES.map((flash) => [flash, sun, sky])),
          // The light at which a flash adds nothing, at every brightness of flash.
          ...AT_A_CLEAR_NOON.flatMap(([sun, sky]) => FLASHES.map((flash) => [flash, sun, sky])),
          // A hair either side of that light, at a full flash.
          ...BESIDE_A_CLEAR_NOON.map(([sun, sky]) => [1, sun, sky]),
          // The numbers that sit on the edges of JavaScript's arithmetic, in each place.
          ...EDGE_NUMBERS.map((number) => [number, 0.5, 0.5]),
          ...EDGE_NUMBERS.map((number) => [1, number, 0.5]),
          ...EDGE_NUMBERS.map((number) => [1, 0.5, number]),
          // Drawn flashes in drawn light: the flash 0–1, the sun 0–1 and the sky 0 to a
          // little above its full share, which is as bright as daylight.js makes it.
          ...seeded(SEED_FLASHES, DRAWN, (random) =>
            [random(), between(random, 0, 1), between(random, 0, 1.08)]),
        ]),
      },
    }
  },
}
