// @ts-check

// The plain rule of the cloud map: how thick the cloud is at each point of the pattern,
// how large the pattern lies over the world and how fast the wind carries it. `cloud-map.js`
// paints it and looks it up on the GPU. `native/rules/src/weather/cloud_pattern.rs` is the
// same rule in Rust.

import { fbm } from '../../shared/noise.mjs'
import { repeatFitting } from '../map-repeat.js'
import { DOWNWIND } from './wind.js'

/**
 * Size wanted for one repeat of the cloud pattern, in meters. It is laid over the world
 * at the nearest size that fits the map a whole number of times each way (`cloudTiles`).
 */
export const CLOUD_TILE = 1900

/** Width and height of the painted cloud map, in texels. */
export const CLOUD_TEXELS = 512

/**
 * How far the clouds travel downwind in a second, as a share of one repeat of the
 * pattern: 0.00427 of 1900 m is a little over 8 meters a second.
 */
export const CLOUD_DRIFT = 0.00427

/**
 * The large masses of cloud: how many times the noise repeats across the pattern, its
 * octaves and its seed, then the two figures that bring it from about ±0.62 to 0–1.
 */
const MASS = Object.freeze({ cycles: 4, octaves: 4, seed: 1201, lift: 0.62, range: 1.24 })

/**
 * The billowing of a cloud's edge: a finer noise folded about zero, so its creases are
 * sharp. `fold` is how hard the fold cuts, `middle` the billow that leaves the mass as it
 * is and `share` how much of the billow is added to the mass.
 */
const BILLOW = Object.freeze({
  cycles: 15, octaves: 4, seed: 1213, fold: 2.2, middle: 0.55, share: 0.17,
})

/**
 * The mottling of the cloud's color: its noise, the darkest gray, 0–255, how far above
 * that the brightest is, and how much bluer than gray the cloud is.
 */
const MOTTLE = Object.freeze({ cycles: 9, octaves: 3, seed: 1229, dark: 232, range: 23, blue: 4 })

/** The largest value of a color byte. */
const BYTE_MAX = 255

/**
 * One texel of the cloud map. Its transparency holds how thick the cloud is at that
 * point, as a smooth field with billowing edges, and its color holds a little mottling.
 * The layer decides how thick the cloud must be to show, so the same map gives a few
 * small clouds on a clear day and a solid sheet under rain.
 *
 * @param {number} u - How far across the pattern, 0–1.
 * @param {number} v - How far down the pattern, 0–1.
 * @returns {[number, number, number, number]} Red, green, blue and thickness, each 0–255.
 */
export function cloudPixel(u, v) {
  const mass = (fbm(u, v, MASS.cycles, MASS.octaves, MASS.seed) + MASS.lift) / MASS.range
  const billow = 1 - Math.abs(fbm(u, v, BILLOW.cycles, BILLOW.octaves, BILLOW.seed)) * BILLOW.fold
  const thick = Math.min(1, Math.max(0, mass + BILLOW.share * (billow - BILLOW.middle)))
  const shade = MOTTLE.dark + Math.round(MOTTLE.range
    * Math.min(1, Math.max(0, 0.5 + fbm(u, v, MOTTLE.cycles, MOTTLE.octaves, MOTTLE.seed))))

  return [shade, shade, Math.min(BYTE_MAX, shade + MOTTLE.blue), Math.round(BYTE_MAX * thick)]
}

/**
 * How large one repeat of the cloud pattern lies over a map: the size nearest
 * `CLOUD_TILE` that fits it a whole number of times each way, so the cloud over a place is
 * the same however many times the map has been gone round to reach it.
 *
 * @param {number} width - How far the map runs east before it wraps, in meters.
 * @param {number} depth - How far it runs south, in meters.
 * @returns {[number, number]} One repeat's size east and south, in meters.
 */
export function cloudTiles(width, depth) {
  return [repeatFitting(CLOUD_TILE, width), repeatFitting(CLOUD_TILE, depth)]
}

/**
 * Where in the cloud pattern to look for the cloud over a point on the ground. Taking
 * the drift away from the lookup carries the pattern itself downwind.
 *
 * @param {number} x - The point, in meters east.
 * @param {number} z - The point, in meters south.
 * @param {number} seconds - The time that carries the clouds, in seconds.
 * @param {number[]} tiles - One repeat's size east and south, in meters, from `cloudTiles`.
 * @returns {[number, number]} Across and down the pattern, in repeats: the pattern
 *   repeats at every whole number.
 */
export function cloudLookup(x, z, seconds, tiles) {
  return [
    x / tiles[0] - seconds * (CLOUD_DRIFT * DOWNWIND.x),
    z / tiles[1] - seconds * (CLOUD_DRIFT * DOWNWIND.z),
  ]
}
