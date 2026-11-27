// @ts-check

// The plain rule of the small life in the air near the avatar: over which country, in
// what light and weather insects fly, how many, where each is and how large it shows.
// `insects.js` draws them. Imported by a relative path, so that this file loads under
// Node and the rule can be tested there. `native/rules/src/wildlife/insects.rs` is the
// same rule in Rust.
import { mulberry32 } from '../../shared/rng.mjs'
import { frameLength } from '../frame-step.js'
import { repeatFitting } from '../map-repeat.js'

/** Most insects in the air around the avatar at once. */
export const SWARM = 40

/** How far from the avatar insects are kept, in meters. */
export const SWARM_RANGE = 16

/** Country with enough growth to have insects in it. */
export const GROWTH = Object.freeze([
  'grass', 'forest', 'scrub', 'jungle', 'savanna', 'swamp', 'farmland', 'road', 'hills',
])

/** Colors of the butterflies' wings: each insect takes the next in turn. */
export const WING_COLORS = Object.freeze([
  '#f2e36a', '#f5f5f0', '#e8843a', '#7fb4e8', '#f2e36a', '#f5f5f0',
])

/** Color of a firefly's light. */
export const GLOW_COLOR = '#d8ff7a'

/** Seed of the insects' places, heights and paces. */
const SEED = 97531

/** How high over the ground an insect keeps, in meters: this, plus up to `HEIGHT_RANGE`. */
const LOWEST = 0.4
const HEIGHT_RANGE = 1.6

/** Where in its flight an insect starts, in seconds of its own time: up to this. */
const PHASE_RANGE = 40

/** How fast an insect's own time runs beside the clock: this, plus up to `PACE_RANGE`. */
const SLOWEST = 0.6
const PACE_RANGE = 0.8

/** Below this much daylight, 0–1, it is night: fireflies, and no butterflies. */
const NIGHT_BELOW = 0.3

/**
 * By day the butterflies come out as the light grows: none at `NIGHT_BELOW`, all of them
 * once the daylight is a third above it, and all of them is `DAY_SHARE` of the swarm.
 */
const DAWN_GAIN = 3
const DAY_SHARE = 0.6

/** The share of the way to the wanted number the swarm goes in a second. */
const SWARM_EASE = 0.5

/** How much of the swarm must be out, 0–1, before it is seen at all. */
const OUT_FROM = 0.02

/**
 * An insect wanders round its own place in two loops, a wide one and a small quick one:
 * each is `[meters, radians per second of its own time east, the same south]`.
 */
const WIDE_LOOP = Object.freeze([1.4, 0.7, 0.6])
const QUICK_LOOP = Object.freeze([0.3, 2.3, 1.9])

/** How far an insect bobs up and down, in meters, and how fast, in radians per second. */
const BOB = 0.25
const BOB_PACE = 1.3

/** How fast a firefly blinks, in radians per second, and how sharply: a power of the sine. */
const BLINK_PACE = 1.7
const BLINK_SHARPNESS = 3

/** A firefly's size, in meters: dark, and how much it gains at its brightest. */
const FIREFLY_DARK = 0.03
const FIREFLY_LIT = 0.07

/**
 * A butterfly's wings: how fast they beat, in radians per second, how wide they show
 * closed and how much wider open, as shares of `BUTTERFLY_WIDTH`, which with
 * `BUTTERFLY_HEIGHT` is its size in meters.
 */
const WINGBEAT = 14
const WINGS_CLOSED = 0.25
const WINGS_OPENING = 0.75
const BUTTERFLY_WIDTH = 0.09
const BUTTERFLY_HEIGHT = 0.07

/**
 * @typedef {object} ShownInsect
 * @property {number} x - Where it is, in meters east.
 * @property {number} y - Its height, in meters.
 * @property {number} z - Where it is, in meters south.
 * @property {number} width - How wide it shows, in meters: 0 for one that is not out.
 * @property {number} height - How tall it shows, in meters.
 * @property {number} depth - Its scale front to back, which a flat insect has none of: 1
 *   for a butterfly, its size for a firefly, 0 for one that is not out.
 */

/**
 * @typedef {object} ShownSwarm
 * @property {boolean} visible - True while any insect is out.
 * @property {boolean} night - True in the dark, when the insects are fireflies: lights of
 *   `GLOW_COLOR` that add to the picture. By day each has its own of the `WING_COLORS`.
 * @property {ShownInsect[]} insects - Every one of the `SWARM`, in a fixed order.
 */

/**
 * Brings a distance from the avatar into the square the insects are kept in.
 *
 * @param {number} value - How far an insect's own place is from the avatar, in meters.
 * @param {number} span - How far the square runs along this axis, in meters.
 * @returns {number} The same less whole squares, from minus half the span up to half.
 */
function wrap(value, span) {
  return ((value % span) + span) % span - span / 2
}

/**
 * Says how much of the swarm should be out.
 *
 * @param {string} terrain - ID of the terrain under the avatar.
 * @param {number} day - How much daylight there is, 0–1.
 * @param {number} calm - How calm and dry the air is, 0–1.
 * @returns {number} The share of the swarm, 0–1: every firefly on a calm night, six
 *   butterflies in ten on a calm day, and none over bare country.
 */
export function insectsWanted(terrain, day, calm) {
  if (!GROWTH.includes(terrain)) {
    return 0
  }

  return calm * (day < NIGHT_BELOW ? 1 : Math.min(1, (day - NIGHT_BELOW) * DAWN_GAIN) * DAY_SHARE)
}

/**
 * Fills the air near the avatar with small life: butterflies over the grass by day and
 * fireflies blinking in the dark.
 *
 * The insects belong to the ground, not to the avatar: each keeps its place as the
 * avatar walks past, and one left behind turns up again ahead. The square they are kept
 * in is as near twice `SWARM_RANGE` on a side as fits the map a whole number of times
 * each way, by the one rule of `map-repeat.js`, so the insects are in the same places a
 * whole map east or south, on a map of any size.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, z: number, terrain: string, day: number, calm: number,
 *   groundAt: (x: number, z: number) => number) => ShownSwarm} Call each frame with the
 *   frame time, the avatar's position in meters, the terrain underfoot, how much daylight
 *   there is and how calm and dry the air is, each 0–1, and `groundAt`, the ground's
 *   height at a point, all in meters. Gives the swarm as it now shows.
 */
export function createInsectSwarm(map) {
  const rng = mulberry32(SEED)
  const across = repeatFitting(SWARM_RANGE * 2, map.width)
  const down = repeatFitting(SWARM_RANGE * 2, map.depth)
  const insects = Array.from({ length: SWARM }, () => ({
    x: rng() * across,
    z: rng() * down,
    height: LOWEST + rng() * HEIGHT_RANGE,
    phase: rng() * PHASE_RANGE,
    pace: SLOWEST + rng() * PACE_RANGE,
  }))
  /** @type {ShownSwarm} */
  const shown = {
    visible: false,
    night: false,
    insects: insects.map(() => ({ x: 0, y: 0, z: 0, width: 0, height: 0, depth: 0 })),
  }
  let seconds = 0
  let share = 0

  return (length, x, z, terrain, day, calm, groundAt) => {
    const dt = frameLength(length)
    const night = day < NIGHT_BELOW

    seconds += dt
    share += (insectsWanted(terrain, day, calm) - share) * Math.min(1, dt * SWARM_EASE)
    shown.night = night
    shown.visible = share > OUT_FROM

    insects.forEach((insect, index) => {
      const t = seconds * insect.pace + insect.phase
      const px = x + wrap(insect.x - x, across)
        + Math.sin(t * WIDE_LOOP[1]) * WIDE_LOOP[0] + Math.sin(t * QUICK_LOOP[1]) * QUICK_LOOP[0]
      const pz = z + wrap(insect.z - z, down)
        + Math.cos(t * WIDE_LOOP[2]) * WIDE_LOOP[0] + Math.cos(t * QUICK_LOOP[2]) * QUICK_LOOP[0]
      const out = index < share * SWARM
      const blink = Math.max(0, Math.sin(t * BLINK_PACE)) ** BLINK_SHARPNESS
      const flap = WINGS_CLOSED + WINGS_OPENING * Math.abs(Math.sin(t * WINGBEAT))
      const firefly = FIREFLY_DARK + FIREFLY_LIT * blink
      const size = !out
        ? [0, 0, 0]
        : night ? [firefly, firefly, firefly] : [BUTTERFLY_WIDTH * flap, BUTTERFLY_HEIGHT, 1]

      Object.assign(shown.insects[index], {
        x: px,
        y: groundAt(px, pz) + insect.height + Math.sin(t * BOB_PACE) * BOB,
        z: pz,
        width: size[0],
        height: size[1],
        depth: size[2],
      })
    })

    return shown
  }
}
