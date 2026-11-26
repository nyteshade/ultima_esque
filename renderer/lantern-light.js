// @ts-check

// The plain rule of the lantern at the avatar's belt: where its light is, how strong it
// is for how much it is needed, and how its flame flickers. `lantern.js` makes the light.
// No imports, so this file loads under Node and the rule can be tested there.
// `native/rules/src/lantern.rs` is the same rule in Rust.

/** How bright the lantern is when it is needed most. */
export const LANTERN_FULL = 20

/** Color of the lantern's flame. */
export const LANTERN_COLOR = '#ffcf8a'

/** How far the lantern's light reaches, in meters, and how fast it falls off with distance. */
export const LANTERN_REACH = 30
export const LANTERN_DECAY = 1.6

/** How far above the avatar's feet the lantern hangs, in meters. */
export const LANTERN_HEIGHT = 1.1

/** The flame is brighter and dimmer by up to this share of itself. */
export const FLICKER = 0.07

/**
 * The flicker is two slow waves multiplied together, so it never quite repeats: how fast
 * each runs, in radians a millisecond.
 */
export const FLICKER_RATES = Object.freeze([0.013, 0.0071])

/**
 * Where the lantern's light is.
 *
 * @param {number} x - The avatar's feet, in meters east.
 * @param {number} y - The avatar's feet, in meters up.
 * @param {number} z - The avatar's feet, in meters south.
 * @returns {[number, number, number]} The light, in meters east, up and south.
 */
export function lanternPlace(x, y, z) {
  return [x, y + LANTERN_HEIGHT, z]
}

/**
 * How bright the lantern is at a moment: its flame is never quite steady.
 *
 * @param {number} need - How much the light is needed, 0–1.
 * @param {number} now - The time, in milliseconds.
 * @returns {number} The light's intensity, `LANTERN_FULL` when it is needed most, give
 *   or take the flicker.
 */
export function lanternStrength(need, now) {
  return LANTERN_FULL * need
    * (1 + FLICKER * Math.sin(now * FLICKER_RATES[0]) * Math.sin(now * FLICKER_RATES[1]))
}
