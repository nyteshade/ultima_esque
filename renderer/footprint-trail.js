// @ts-check

// The plain rule of the avatar's footprints: when a print is left, where, under which
// foot and which way it points. `footprints.js` draws them. It imports only a plain rule,
// by a relative path, so this file loads under Node and the rule can be tested there.
// `native/rules/src/footprints.rs` is the same rule in Rust.

import { nearestCopy } from '../shared/wrap.mjs'

/** How many prints stay on the ground before the oldest is smoothed over. */
export const PRINTS = 90

/** Distance walked between one print and the next, in meters. */
export const STRIDE = 0.75

/** Ground soft enough to take a print. */
export const SOFT = Object.freeze(['snow', 'desert', 'tundra'])

/**
 * A move of more than this in one call, in meters, is not a step: the avatar was put
 * somewhere else (a door, a waystone), and the trail starts again from there. Crossing
 * the map's seam is a step like any other: the move is measured to the nearest copy.
 */
export const NOT_A_STEP = 5

/** How far to the side of the avatar's path each foot comes down, in meters. */
export const FOOT_APART = 0.14

/** How far above the ground a print is drawn, in meters, so the ground does not hide it. */
export const PRINT_LIFT = 0.03

/**
 * A print is a disc of `PRINT_DISC` meters radius with `PRINT_DISC_SIDES` straight
 * sides, drawn `PRINT_ACROSS` as wide and `PRINT_ALONG` as long: 6.5 cm by 15 cm from
 * its middle.
 */
export const PRINT_DISC = 0.5
export const PRINT_DISC_SIDES = 10
export const PRINT_ACROSS = 0.13
export const PRINT_ALONG = 0.3

/** Color of a print, and how much of the ground under it it hides, 0–1. */
export const PRINT_COLOR = '#3a3f4a'
export const PRINT_OPACITY = 0.45

/**
 * @typedef {object} Footprint
 * @property {number} slot - Which of the `PRINTS` this one takes the place of.
 * @property {number} x - Middle of the print, in meters east, beside where the avatar was
 *   handed over: wrapped if that was.
 * @property {number} z - Middle of the print, in meters south, likewise.
 * @property {number} turn - Which way the foot was going, in radians: 0 is south, a
 *   quarter turn is east.
 * @property {number} count - How many prints are on the ground with this one, `PRINTS`
 *   at most.
 */

/**
 * Creates the rule of the avatar's footprints in snow and sand: a trail of left and
 * right prints that follows it, the newest taking the place of the oldest.
 *
 * Prints are `STRIDE` apart along the avatar's path whatever the frame's length: each is
 * left a stride on from the one before, not where the frame that found the stride run
 * out happened to end. One print is left a call; a call that covers several strides
 * (a run of 20 m a second at ten frames a second covers two and a half) leaves the last
 * whole one and lets the others go.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(x: number, z: number, terrain: string, walking: boolean) => Footprint | null}
 *   Call each frame with the avatar's position in meters, wrapped or not, the terrain
 *   underfoot and whether the avatar is on foot. Gives the print left this frame, or
 *   `null` on a frame that leaves none.
 */
export function createFootprintTrail(map) {
  const last = { x: NaN, z: NaN }
  let next = 0

  return (x, z, terrain, walking) => {
    // Measured from the copy of the last print's place that is nearest the avatar, which
    // is that place itself unless a seam of the map was crossed since.
    const dx = x - nearestCopy(last.x, x, map.width)
    const dz = z - nearestCopy(last.z, z, map.depth)
    const far = Math.hypot(dx, dz)

    if (Number.isNaN(far) || far > NOT_A_STEP) {
      last.x = x
      last.z = z

      return null
    }

    if (far < STRIDE) {
      return null
    }

    // The foot came down a whole number of strides on from the last, short of where the
    // avatar now is by what it has walked into the next stride.
    const short = far % STRIDE

    last.x = x - dx / far * short
    last.z = z - dz / far * short

    if (!walking || !SOFT.includes(terrain)) {
      return null
    }

    const side = next % 2 === 0 ? FOOT_APART : -FOOT_APART
    const slot = next % PRINTS

    next++

    return {
      slot,
      x: last.x + dz / far * side,
      z: last.z - dx / far * side,
      turn: Math.atan2(dx, dz),
      count: Math.min(PRINTS, next),
    }
  }
}
