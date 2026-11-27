// @ts-check

// The plain rule of the bats that hunt overhead at dusk: when they are out and how each
// flits round the avatar. `bats.js` draws them. Imports nothing from the page, so this
// file loads under Node and the rule can be tested there.
// `native/rules/src/wildlife/bats.rs` is the same rule in Rust.
import { facing, stepAcross } from '../facing.js'
import { frameLength } from '../frame-step.js'

/** How many bats hunt round the avatar. */
export const BAT_COUNT = 6

/** Color of a bat. */
export const BAT_COLOR = '#17141a'

/** How much the bats must be out, 0–1, before any is seen. */
const OUT_FROM = 0.2

/**
 * Each bat starts this much further round its rhythm than the one before, in seconds, and
 * this much further round its circle, in radians.
 */
const PHASE_APART = 2.1
const TURN_APART = 1

/** The radius of the first bat's circle, in meters, and how much wider each next one is. */
const NEAREST_CIRCLE = 5
const CIRCLE_APART = 1.7

/**
 * How fast a bat goes round, in radians per second: the steady part, and the part that
 * comes and goes at `TURNING_RHYTHM` radians per second of its own time.
 */
const TURNING = 1.6
const TURNING_SWING = 1.4
const TURNING_RHYTHM = 1.3

/**
 * How far out a bat flies, as shares of its circle: the steady part, and the part that
 * comes and goes at `REACH_RHYTHM` radians per second.
 */
const REACH = 0.7
const REACH_SWING = 0.3
const REACH_RHYTHM = 0.7

/**
 * How high a bat flies above the point it hunts round, in meters: this, plus `HIGHER`
 * for each meter of its circle, plus a dip and climb of `DIP` at `DIP_RHYTHM` radians per
 * second.
 */
const OVERHEAD = 1.3
const HIGHER = 0.14
const DIP = 0.9
const DIP_RHYTHM = 2.3

/** How fast the wings beat, in radians per second, and how far they swing, in radians. */
const WINGBEAT = 26
const WING_SWING = 0.9

/**
 * @typedef {object} ShownBat
 * @property {boolean} visible - True while the bat is out.
 * @property {number} x - Where it is, in meters east.
 * @property {number} y - Its height, in meters.
 * @property {number} z - Where it is, in meters south.
 * @property {number} heading - Which way it faces, in radians: 0 is south.
 * @property {number} wing - How far its wings are raised, in radians: one wing is turned
 *   by this and the other by its opposite.
 */

/**
 * Creates the bats that come out at dusk: small dark shapes that flit and jink a few
 * meters overhead, hunting the insects that rise in the evening air.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, y: number, z: number, out: number) => ShownBat[]} Call
 *   each frame with the frame time, a point in meters to hunt round (the avatar's head)
 *   and how much the bats are out, 0–1: nothing by day, everything in the dark. Gives
 *   every one of the `BAT_COUNT`, in a fixed order, as it now shows. A bat that is not out
 *   stays where it was last seen.
 */
export function createBatColony(map) {
  const bats = Array.from({ length: BAT_COUNT }, (_, index) => ({
    phase: index * PHASE_APART,
    turn: index * TURN_APART,
    radius: NEAREST_CIRCLE + index * CIRCLE_APART,
  }))
  /** @type {ShownBat[]} */
  const shown = bats.map(() => ({ visible: false, x: 0, y: 0, z: 0, heading: 0, wing: 0 }))

  return (length, x, y, z, out) => {
    const dt = frameLength(length)

    bats.forEach((bat, index) => {
      const seen = shown[index]

      seen.visible = out > OUT_FROM

      if (!seen.visible) {
        return
      }

      bat.phase += dt

      // A bat never flies straight: its circle tightens and widens and it dips and
      // climbs, each to a rhythm of its own.
      bat.turn += dt * (TURNING + Math.sin(bat.phase * TURNING_RHYTHM) * TURNING_SWING)

      const reach = bat.radius * (REACH + REACH_SWING * Math.sin(bat.phase * REACH_RHYTHM))
      const px = x + Math.sin(bat.turn) * reach
      const pz = z + Math.cos(bat.turn) * reach
      const py = y + OVERHEAD + bat.radius * HIGHER + Math.sin(bat.phase * DIP_RHYTHM) * DIP
      const beat = Math.sin(bat.phase * WINGBEAT)

      seen.heading = facing(
        stepAcross(px, seen.x, map.width), stepAcross(pz, seen.z, map.depth),
      )
      seen.x = px
      seen.y = py
      seen.z = pz
      seen.wing = beat * WING_SWING
    })

    return shown
  }
}
