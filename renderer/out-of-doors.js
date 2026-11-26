// @ts-check

// The plain rule of who is out at their work in the open world: until the lamps are lit
// so far, and while the rain holds off. The chunk builders ask it each frame. Imported by
// a relative path, so this file loads under Node. `native/rules/src/out_of_doors.rs` is
// the same rule in Rust.

import { DRIVEN_IN } from './weather/outlook.js'

/**
 * How brightly the lamps must glow, as `lampGlow` gives it from 0 by day to 1.6 at night,
 * before each kind of worker goes in. Farmhands leave the fields as the lamps are first
 * lit; the gulls leave the pier a little after; the angler, the miller and the lighthouse
 * keeper stay at their posts until it is well dark.
 */
export const FARMHANDS_UNTIL = 0.5
export const GULLS_UNTIL = 0.6
export const POSTS_UNTIL = 1.1

/**
 * Says whether someone who works outdoors is out now.
 *
 * @param {number} lamp - How brightly the lamps glow, 0 by day to 1.6 at night.
 * @param {number} fall - How hard rain or snow is falling, 0–1.
 * @param {number} until - The glow at which they go in: one of the figures above.
 * @returns {boolean} True while the lamps glow less than that and less is falling than
 *   drives people in.
 */
export function outOfDoors(lamp, fall, until) {
  return lamp < until && fall < DRIVEN_IN
}
