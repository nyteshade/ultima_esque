// @ts-check

// The plain rule of a lightning bolt: how far off it falls, on which bearing, and the
// path it takes from the cloud to the ground. `bolt.js` draws it. No imports, so this
// file loads under Node. `native/rules/src/weather/bolt_path/` is the same rule in Rust.

/** How many kinks a bolt has between cloud and ground. */
export const KINKS = 14

/** How far away a bolt is drawn, at its nearest and farthest, in meters. */
export const BOLT_NEAR = 900
export const BOLT_FAR = 2400

/** Thunder that follows after this long, in seconds, or longer puts the bolt at its farthest. */
export const FAR_THUNDER = 3.9

/** Height a bolt starts from, in meters above its foot. */
export const BOLT_TOP = 620

/** How far below the eye a bolt's foot is put, in meters, so it ends behind the land. */
export const BOLT_FOOT_BELOW_EYE = 20

/** How far below its foot the trunk runs on, in meters. */
const TRUNK_OVERRUN = 40

/**
 * Half a bolt's thickness at its top, as a share of how far off it is, so every bolt
 * looks as thick.
 */
const WIDTH_PER_METER = 0.0035

/** How much of its thickness a ribbon has lost by its lower end. */
const TAPER = 0.6

/** The widest a kink throws the path sideways, either way, as a share of the ribbon's fall. */
const KINK_REACH = 0.09

/** The farthest the trunk and the fork lean over their whole fall, either way, in meters. */
const TRUNK_LEAN = 240
const FORK_LEAN = 420

/** The fork leaves the trunk at one of this many kinks, the first of them this far down. */
const FORK_FIRST_KINK = 3
const FORK_KINKS = 5

/** The fork falls this share of the height it starts at, and is this share as thick. */
const FORK_FALL = 0.45
const FORK_WIDTH = 0.5

/**
 * The flash, 0–1, is brightened this much for the bolt's opacity; at `BOLT_SHOWS_FROM`
 * and below no bolt shows.
 */
export const BOLT_GAIN = 1.6
export const BOLT_SHOWS_FROM = 0.02

/**
 * @typedef {object} Bolt
 * @property {number} away - How far off the bolt falls, in meters.
 * @property {number} bearing - Which way it lies from the eye, in radians: 0 is south
 *   (+z), a quarter turn is east (+x). The bolt is also turned by this about the upright
 *   axis, so its kinks lie across the line of sight.
 * @property {number[][]} trunk - The trunk's `KINKS + 1` points from the cloud down, each
 *   `[across, height, half]`: meters across the view from the bolt's middle, meters above
 *   its foot, and half the ribbon's thickness there, in meters.
 * @property {number[][]} fork - The fork's points, the same way; its first is a point of
 *   the trunk.
 */

/**
 * Lays one ribbon from a start point downward, wandering sideways as it goes.
 *
 * @param {() => number} random - A source of numbers from 0 up to but not 1.
 * @param {number} x - Start, across the view, in meters.
 * @param {number} y - Start height, in meters.
 * @param {number} drop - How far it falls, in meters.
 * @param {number} width - Half its thickness at the top, in meters.
 * @param {number} lean - How far it drifts sideways over its fall, in meters.
 * @returns {number[][]} The points it passes through, as `[across, height, half]`.
 */
function lay(random, x, y, drop, width, lean) {
  const path = []
  let at = x

  for (let i = 0; i <= KINKS; i++) {
    const down = i / KINKS

    path.push([at, y - drop * down, width * (1 - TAPER * down)])
    at += (random() - 0.5) * drop * KINK_REACH + lean / KINKS
  }

  return path
}

/**
 * Draws the bolt of one strike: a jagged line from the cloud to the ground somewhere off
 * in the distance, with one fork.
 *
 * @param {number} seconds - The delay before the strike's thunder, in seconds. Thunder
 *   that follows sooner means a bolt that fell nearer.
 * @param {() => number} random - A source of numbers from 0 up to but not 1.
 * @returns {Bolt} The bolt.
 */
export function layBolt(seconds, random) {
  const away = BOLT_NEAR + (BOLT_FAR - BOLT_NEAR) * Math.min(1, seconds / FAR_THUNDER)
  const bearing = random() * Math.PI * 2
  const width = away * WIDTH_PER_METER
  const trunk = lay(
    random, 0, BOLT_TOP, BOLT_TOP + TRUNK_OVERRUN, width, (random() - 0.5) * TRUNK_LEAN,
  )
  const branch = trunk[FORK_FIRST_KINK + Math.floor(random() * FORK_KINKS)]
  const fork = lay(
    random, branch[0], branch[1], branch[1] * FORK_FALL, width * FORK_WIDTH,
    (random() - 0.5) * FORK_LEAN,
  )

  return { away, bearing, trunk, fork }
}

/**
 * Where a bolt stands in the world.
 *
 * @param {Bolt} bolt - The bolt.
 * @param {number} x - The eye, in meters east.
 * @param {number} y - The eye's height, in meters.
 * @param {number} z - The eye, in meters south.
 * @returns {[number, number, number]} The bolt's foot, which its points are measured from.
 */
export function boltFoot(bolt, x, y, z) {
  return [
    x + Math.sin(bolt.bearing) * bolt.away,
    y - BOLT_FOOT_BELOW_EYE,
    z + Math.cos(bolt.bearing) * bolt.away,
  ]
}

/**
 * How the bolt shows for a flash.
 *
 * @param {number} flash - How bright the flash is, 0–1.
 * @returns {{ opacity: number, visible: boolean }} How much of its light the bolt adds to
 *   the picture, 0–1, and whether it is drawn at all.
 */
export function boltGlow(flash) {
  return { opacity: Math.min(1, flash * BOLT_GAIN), visible: flash > BOLT_SHOWS_FROM }
}
