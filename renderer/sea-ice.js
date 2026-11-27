// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rule can be tested there.
import { fbm, smoothstep } from '../shared/noise.mjs'
import { repeatFitting } from './map-repeat.js'

/** Latitudes, 0 at the equator and 1 at a pole, where sea ice begins and where it is solid. */
export const ICE_FROM = 0.86
export const ICE_FULL = 0.97

/**
 * Sizes wanted for the large and the small pattern the floes are broken into, in meters.
 * `floeSpans` gives the sizes used: the nearest that repeat a whole number of times
 * across the map.
 */
export const FLOE_SPANS = Object.freeze([140, 31])

/** How much the large and the small pattern each count toward where the ice breaks. */
export const FLOE_WEIGHTS = Object.freeze([0.65, 0.35])

/** How much of the pattern is ice at the edge of the ice and at the pole: less is more. */
export const FLOE_EDGES = Object.freeze([0.78, 0.34])

/** How far above the breaking point the pattern must rise for the ice to be whole, in map value. */
const FLOE_EDGE_WIDTH = 0.025

/** How icy the latitude must be before floes show at full strength, 0–1. */
const FLOE_FADE_IN = 0.05

/** Lattice cells across one repeat of the floe map in its first octave. */
const FLOE_CYCLES = 3

/** Octaves of noise in the floe map. */
const FLOE_OCTAVES = 4

/** Seed of the floe map's noise. */
const FLOE_SEED = 1601

/**
 * The noise, which runs from -1 to 1, is lifted by this and divided by `FLOE_NOISE_RANGE`
 * to fill 0–1, stretched a little so its extremes are cut off.
 */
const FLOE_NOISE_LIFT = 0.62

/** Twice `FLOE_NOISE_LIFT`. */
const FLOE_NOISE_RANGE = 1.24

const fract = (/** @type {number} */ x) => x - Math.floor(x)

/**
 * The value painted into the floe map at a point, 0–1. The water's shader reads the same
 * map as a texture, whose rows run the other way up from the painting, so `seaIceAt`
 * turns `v` over before asking.
 *
 * @param {number} u - Position across the pattern, in repeats.
 * @param {number} v - Position along the pattern, in repeats.
 * @returns {number} The map there.
 */
export function floePattern(u, v) {
  return Math.min(1, Math.max(0,
    (fbm(fract(u), fract(v), FLOE_CYCLES, FLOE_OCTAVES, FLOE_SEED) + FLOE_NOISE_LIFT)
      / FLOE_NOISE_RANGE))
}

/**
 * The sizes of the large and the small floe pattern along one side of a map, in meters:
 * `FLOE_SPANS`, each fitted to repeat a whole number of times before the map wraps, so
 * that a floe is where it is however the point was reached.
 *
 * @param {number} mapMeters - How far the map runs that way before it wraps, in meters.
 * @returns {number[]} The two sizes, in meters.
 */
export function floeSpans(mapMeters) {
  return FLOE_SPANS.map((span) => repeatFitting(span, mapMeters))
}

/**
 * Says how far the sea has frozen over at a distance down the map: 0 where there is no
 * ice at all, 1 from where the pack is solid, and between the two where floes thin out
 * toward open water. The swell and the tide die away by as much.
 *
 * @param {number} z - How far down the map the point is, in meters.
 * @param {number} depthOfMap - How far the map runs from pole to pole and back, in meters.
 * @returns {number} 0–1. NaN for a depth of zero or a number that is not finite.
 */
export function iceCover(z, depthOfMap) {
  const latitude = Math.abs(fract(z / depthOfMap) - 0.5) * 2

  return smoothstep(ICE_FROM, ICE_FULL, latitude)
}

/**
 * Says how much ice covers the sea at a point: none over most of the map, scattered
 * floes toward the poles and solid pack at them.
 *
 * Both the picture of the ice and whether the avatar can stand on it come from here and
 * from the constants above, which the water's shader repeats. The answer is the same a
 * whole map further on in either direction, as the world is.
 *
 * @param {number} x - The point, in meters.
 * @param {number} z - The point, in meters.
 * @param {number} widthOfMap - How far the map runs from west to east before it wraps, in
 *   meters.
 * @param {number} depthOfMap - How far the map runs from pole to pole and back, in
 *   meters. Both above zero: `loadWorld` refuses a manifest whose map has no width or
 *   height or whose tiles have no size, so a loaded world always gives them.
 * @returns {number} 0 for open water, 1 for ice, and between the two at a floe's edge.
 *   NaN for a width or depth of zero or a number that is not finite.
 */
export function seaIceAt(x, z, widthOfMap, depthOfMap) {
  const icy = iceCover(z, depthOfMap)

  if (icy <= 0) {
    return 0
  }

  const across = floeSpans(widthOfMap)
  const along = floeSpans(depthOfMap)
  const map = FLOE_WEIGHTS.reduce((sum, weight, index) =>
    sum + weight * floePattern(x / across[index], 1 - fract(z / along[index])), 0)
  const edge = FLOE_EDGES[0] + (FLOE_EDGES[1] - FLOE_EDGES[0]) * icy

  return smoothstep(edge, edge + FLOE_EDGE_WIDTH, map) * smoothstep(0, FLOE_FADE_IN, icy)
}
