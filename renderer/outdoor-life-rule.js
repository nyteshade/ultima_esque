// @ts-check

// The plain rules of what is abroad in the open world at a moment: how willing the
// rabbits, the bats and the insects are to be out, when breath shows and dust rises, and
// where fish rise and rain pocks the water. `outdoor-life.js` makes the creatures and
// hands each what these say. Imported by relative paths, so this file loads under Node
// and the rules can be tested there. `native/rules/src/outdoor_life/` is the same in Rust.
import { frameLength } from './frame-step.js'
import { RING_COUNT } from './ripple-rings.js'

/** Country with enough insects over it at night for bats to hunt there. */
export const BAT_COUNTRY = Object.freeze([
  'grass', 'forest', 'scrub', 'jungle', 'savanna', 'swamp', 'farmland', 'road', 'hills',
])

/** Rabbits are all out once there is one part in this of full daylight. */
const RABBITS_BY = 3

/** Bats begin to come out as the daylight falls below this, 0–1. */
const DUSK = 0.42

/** Bats are all out once the daylight is one part in this below `DUSK`. */
const BATS_BY = 5

/** How far above the camera's focus, the avatar's chest, the bats hunt, in meters. */
export const BATS_OVERHEAD = 1.6

/** How far above the camera's focus the avatar's mouth is, in meters. */
export const MOUTH_ABOVE_FOCUS = 0.2

/** How far above its feet a diver's head is, where the bubbles leave, in meters. */
export const HEAD_ABOVE_FEET = 0.6

/** The avatar breathes its hardest from this speed up, in tiles per second. */
const FULL_EFFORT = 3

/** How much of the insects a full wind keeps down. */
const WIND_ON_INSECTS = 0.6

/** How far across the ring of a ship's wake grows, in meters. */
export const WAKE_SIZE = 9

/** How long before the first fish rises, in seconds of a still midday. */
const FIRST_RISE = 3

/**
 * Fish rise faster as the light goes: the wait runs down at this less the daylight, so
 * nearly three times as fast in the dark as at noon.
 */
const RISE_IN_THE_DARK = 1.4

/** How much of the rising a full wind stops. */
const WIND_ON_RISES = 0.7

/** How far from the avatar a fish may rise, east and south, in meters. */
const RISE_REACH = 16

/** The wait before the next rise, in seconds of a still midday: this, plus up to `RISE_GAP`. */
const SOONEST_RISE = 2
const RISE_GAP = 7

/** Water must be this deep for a fish to rise in it, in meters. */
const RISE_DEPTH = 0.5

/** How far across the two rings of a rise grow, in meters. */
export const RISE_RINGS = Object.freeze([1.1, 2.3])

/** How many drops a second the hardest rain is counted as near the avatar. */
const DROPS_A_SECOND = 60

/** The side of the square round the avatar the drops fall in, in meters. */
const RAIN_SQUARE = 30

/** Water must be this deep for a drop to leave a ring on it, in meters. */
const DROP_DEPTH = 0.05

/** How far across a drop's ring grows, in meters: this, plus up to `DROP_RING_RANGE`. */
const SMALLEST_DROP_RING = 0.5
const DROP_RING_RANGE = 0.7

/**
 * @typedef {object} Ring
 * @property {number} x - Middle of the ring, in meters east.
 * @property {number} z - Middle of the ring, in meters south.
 * @property {number} size - How far across it grows, in meters.
 */

/**
 * Says how willing rabbits are to be out: by day and at dusk, in dry weather. Falling
 * snow does not keep them in.
 *
 * @param {number} day - How much daylight there is, 0–1.
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @param {boolean} freezing - True where what falls is snow.
 * @returns {number} How willing, 0–1.
 */
export function rabbitsOut(day, fall, freezing) {
  return Math.min(1, day * RABBITS_BY) * (1 - (freezing ? 0 : fall))
}

/**
 * Says how much the bats are out: from dusk to dawn in fair weather, over country with
 * insects in it, and not where it is freezing.
 *
 * @param {number} day - How much daylight there is, 0–1.
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @param {string} terrain - ID of the terrain under the avatar.
 * @param {boolean} freezing - True where what falls is snow.
 * @param {boolean} underwater - True while the camera is under the sea.
 * @returns {number} How much they are out: 1 in the dark, and below nothing by day.
 */
export function batsOut(day, fall, terrain, freezing, underwater) {
  return freezing || underwater || !BAT_COUNTRY.includes(terrain)
    ? 0
    : Math.min(1, (DUSK - day) * BATS_BY) * (1 - fall)
}

/**
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @param {number} wind - How hard the wind is blowing, 0–1.
 * @returns {number} How calm and dry the air is for insects, 0–1.
 */
export function insectsCalm(fall, wind) {
  return (1 - fall) * (1 - wind * WIND_ON_INSECTS)
}

/**
 * @param {string} terrain - ID of the terrain under the avatar.
 * @param {boolean} underwater - True while the camera is under the sea.
 * @returns {string} The country the insects are asked about: none under water.
 */
export function insectCountry(terrain, underwater) {
  return underwater ? '' : terrain
}

/**
 * @param {string} terrain - ID of the terrain under the avatar.
 * @param {boolean} underwater - True while the camera is under the sea.
 * @param {boolean} freezing - True where what falls is snow.
 * @returns {string} The country the falling leaves are asked about: none under water
 *   or in the cold.
 */
export function leafCountry(terrain, underwater, freezing) {
  return underwater || freezing ? '' : terrain
}

/**
 * @param {boolean} flying - True while the avatar is flying.
 * @param {boolean} swimming - True while it is swimming.
 * @returns {boolean} True while it is on its feet, and so leaves footprints.
 */
export function onFoot(flying, swimming) {
  return !flying && !swimming
}

/**
 * @param {boolean} freezing - True where the air is cold enough for breath to show.
 * @param {boolean} flying - True while the avatar is flying.
 * @param {boolean} swimming - True while it is swimming.
 * @returns {boolean} True while its breath shows.
 */
export function breathShows(freezing, flying, swimming) {
  return freezing && onFoot(flying, swimming)
}

/**
 * @param {number} speed - How fast the avatar is going, in tiles per second.
 * @returns {number} How hard it is working, for how fast it breathes: up to 1.
 */
export function breathEffort(speed) {
  return Math.min(1, speed / FULL_EFFORT)
}

/**
 * @param {number} speed - How fast the avatar is going, in tiles per second.
 * @param {number} tileSizeMeters - Side of a tile, in meters.
 * @param {boolean} flying - True while the avatar is flying.
 * @param {boolean} swimming - True while it is swimming.
 * @returns {number} How fast it is running over the ground, for the dust it raises, in
 *   meters per second: nothing off its feet.
 */
export function runnerSpeed(speed, tileSizeMeters, flying, swimming) {
  return flying || swimming ? 0 : speed * tileSizeMeters
}

/**
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @param {boolean} freezing - True where what falls is snow.
 * @returns {number} How dry the ground is, for the dust a runner raises, 0–1.
 */
export function dustDryness(fall, freezing) {
  return freezing ? 0 : 1 - fall
}

/**
 * Says whether a fish can rise at a place: in water deep enough, and not through ice.
 *
 * @param {number} ground - Height of the ground there, in meters.
 * @param {number} footing - Height of what there is to stand on there, in meters: the
 *   ground, or a floe of sea ice.
 * @param {number} sea - Height of mean sea level, in meters.
 * @returns {boolean} True where a rise leaves its rings.
 */
export function fishCanRise(ground, footing, sea) {
  return ground < sea - RISE_DEPTH && footing < sea
}

/**
 * Creates the rising of fish on any water near by. They rise most in the calm of morning
 * and evening.
 *
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 * @returns {(dt: number, x: number, z: number, day: number, wind: number) =>
 *   { x: number, z: number } | null} Call each frame with the frame time, the avatar's
 *   place in meters, how much daylight there is and how hard the wind blows, each 0–1.
 *   Gives the place a fish tries to rise at this frame, in meters, or `null`. Ask
 *   `fishCanRise` whether it can; if so it leaves a ring of each of the `RISE_RINGS`.
 */
export function createFishRises(random = Math.random) {
  let rise = FIRST_RISE

  return (dt, x, z, day, wind) => {
    rise -= frameLength(dt) * (RISE_IN_THE_DARK - day) * (1 - wind * WIND_ON_RISES)

    if (!(rise <= 0)) {
      return null
    }

    const fx = x + (random() * 2 - 1) * RISE_REACH
    const fz = z + (random() * 2 - 1) * RISE_REACH

    rise = SOONEST_RISE + random() * RISE_GAP

    return { x: fx, z: fz }
  }
}

/**
 * @param {number} fall - How hard it is said to be falling.
 * @returns {number} How hard it is taken to be falling, 0–1: nothing for what is not a
 *   number above zero, and no more than the hardest rain.
 */
function rainShare(fall) {
  return fall > 0 ? Math.min(1, fall) : 0
}

/**
 * Creates the rain's pocking of any water near the avatar with small rings.
 *
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 * @returns {(dt: number, x: number, z: number, fall: number, freezing: boolean,
 *   groundAt: (x: number, z: number) => number, sea: number) => Ring[]} Call each frame
 *   with the frame time, the avatar's place in meters, how hard it is falling, 0–1,
 *   whether what falls is snow, which leaves water unmarked, the height of the ground at
 *   a point and of mean sea level, all in meters. Gives the rings this frame's drops
 *   start: never more than there are rings to show them (`RING_COUNT`), whatever it is
 *   told. The frame's length is taken as `frameLength` has it, and a fall that is not a
 *   number above zero is no rain.
 */
export function createRainRings(random = Math.random) {
  let drops = 0

  return (dt, x, z, fall, freezing, groundAt, sea) => {
    /** @type {Ring[]} */
    const rings = []

    drops += frameLength(dt) * DROPS_A_SECOND * (freezing ? 0 : rainShare(fall))

    // No more drops are let fall in a frame than there are rings to show them; the
    // whole drops beyond that are lost, and only the part of a drop is carried on.
    const falling = Math.min(RING_COUNT, Math.floor(drops))

    drops -= Math.floor(drops)

    for (let drop = 0; drop < falling; drop++) {
      const rx = x + (random() - 0.5) * RAIN_SQUARE
      const rz = z + (random() - 0.5) * RAIN_SQUARE

      if (groundAt(rx, rz) < sea - DROP_DEPTH) {
        rings.push({ x: rx, z: rz, size: SMALLEST_DROP_RING + random() * DROP_RING_RANGE })
      }
    }

    return rings
  }
}
