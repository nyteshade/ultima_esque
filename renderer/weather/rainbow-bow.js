// @ts-check

// The plain rule of the rainbow: when one stands in the sky, how bright, where and how
// wide its ring is and which colors it has. `rainbow.js` draws it. It imports only another
// plain rule, so this file loads under Node. `native/rules/src/weather/rainbow_bow.rs` is
// the same rule in Rust.

import { frameLength } from '../frame-step.js'

/** How far away the bow is drawn, in meters. It is a thing of light, so any distance does. */
export const BOW_REACH = 2600

/**
 * How far out from the point directly opposite the sun the bow's inner and outer edges
 * lie, in degrees: sunlight comes back out of falling rain 42 degrees from where it went in.
 */
export const BOW_INNER_DEGREES = 40.4
export const BOW_OUTER_DEGREES = 42.6

/** The bow's colors from its inner edge to its outer one. */
export const BOW_BANDS = ['#5a3fd0', '#3f6fe0', '#3fc0d0', '#4fd05a', '#e8e04a', '#f0903a', '#e84a3a']

/**
 * The color at the bow's very edges: black, which fades the bow out, since it is added
 * to the picture and not laid over it.
 */
export const BOW_EDGE = '#000000'

/** A bow fainter than this, 0–1, is not drawn. */
export const BOW_SHOWS_FROM = 0.01

/** How much of its light the brightest bow adds to the picture. */
export const BOW_OPACITY = 0.7

/**
 * How long rain goes on falling yonder after the cloud here has broken, in seconds: the
 * memory of a shower fades from 1 to 0 over this long.
 */
export const SHOWER_LINGERS = 70

/** A shower, 0–1, is this much brighter as a bow, up to a full one. */
const SHOWER_GAIN = 1.4

/**
 * Sunlight, as a share of a clear day, must be above this for a bow, and what is above
 * it is scaled by `SUN_GAIN`.
 */
const SUN_FROM = 0.45
const SUN_GAIN = 1.8

/**
 * The sun must stand lower than this, as the upward part of the unit vector toward it
 * (about 38 degrees up), or the whole ring is under the land.
 */
export const SUN_BELOW = 0.62

/**
 * @param {number} degrees - An angle out from the point opposite the sun.
 * @returns {number} How far from the middle of the ring that is, in meters, at `BOW_REACH`.
 */
const ringRadius = (degrees) => BOW_REACH * Math.tan(degrees * Math.PI / 180)

/** Radius of the bow's inner and outer edges where it is drawn, in meters. */
export const BOW_INNER = ringRadius(BOW_INNER_DEGREES)
export const BOW_OUTER = ringRadius(BOW_OUTER_DEGREES)

/**
 * How many rings of faces the bow is drawn with: one between each color and the next,
 * and one to fade at each edge.
 */
export const BOW_RINGS = BOW_BANDS.length + 1

/**
 * How much rain is in the air somewhere in view: what is falling here now, or the fading
 * memory of the last shower.
 *
 * @param {number} showers - The answer of the frame before, 0–1; 0 to begin with.
 * @param {number} fall - How hard rain is coming down here, 0–1.
 * @param {number} dt - The frame's length, in seconds, as `frameLength` takes it.
 * @returns {number} 0–1.
 */
export function showersAfter(showers, fall, dt) {
  return Math.max(fall, showers - frameLength(dt) / SHOWER_LINGERS)
}

/**
 * How bright the rainbow is. It needs rain in the air and the sun out at once, which
 * mostly happens as a shower is passing.
 *
 * @param {number} showers - How much rain is in the air, from `showersAfter`.
 * @param {number} sun - Sunlight under the weather, as a share of a clear day.
 * @param {number} day - How much it is day, 0–1.
 * @param {number} sunHeight - The upward part of the unit vector toward the sun.
 * @param {boolean} unseen - True under a roof, under ground, or where it is freezing.
 * @returns {number} 0 for none to 1 for the brightest.
 */
export function bowStrength(showers, sun, day, sunHeight, unseen) {
  return unseen
    ? 0
    : Math.min(1, showers * SHOWER_GAIN) * Math.max(0, sun - SUN_FROM) * SUN_GAIN
      * day * (sunHeight < SUN_BELOW ? 1 : 0)
}

/**
 * The color of the bow at a point between its edges.
 *
 * @param {number} across - 0 at the inner edge to 1 at the outer.
 * @returns {string} One of `BOW_BANDS`, or `BOW_EDGE` at either edge.
 */
export function bowColor(across) {
  const band = Math.round(across * BOW_RINGS) - 1

  // Written so that a place that is not a number is an edge too, never no color at all.
  return band >= 0 && band < BOW_BANDS.length ? BOW_BANDS[band] : BOW_EDGE
}

/**
 * Where the middle of the bow's ring stands: opposite the sun. The ring faces the eye.
 *
 * @param {number[]} eye - The eye, in meters: east, up, south.
 * @param {number[]} sun - The unit vector toward the sun, the same way.
 * @returns {number[]} The middle of the ring, in meters.
 */
export function bowMiddle(eye, sun) {
  return eye.map((at, axis) => at + sun[axis] * -BOW_REACH)
}

/**
 * How the bow shows.
 *
 * @param {number} strength - How bright the bow is, from `bowStrength`.
 * @returns {{ visible: boolean, opacity: number }} Whether it is drawn, and how much of
 *   its light it adds to the picture.
 */
export function bowGlow(strength) {
  return { visible: strength > BOW_SHOWS_FROM, opacity: strength * BOW_OPACITY }
}
