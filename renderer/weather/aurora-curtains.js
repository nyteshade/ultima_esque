// @ts-check

// The plain rule of the aurora: when it shows and how bright, where its curtains hang,
// how they fold, and how each brightens and fades. `aurora.js` draws them.
// `native/rules/src/weather/aurora_curtains/` is the same rule in Rust.

import { mulberry32 } from '../../shared/rng.mjs'

/** Width and height of the painted curtain, in texels: one ray to each texel across. */
export const RAYS = 512
export const RAY_TEXELS = 128

/** Seed the rays' brightnesses are drawn from. */
const RAY_SEED = 2718

/**
 * Each ray is as bright as the one before it, give or take up to half of `RAY_STEP`, and
 * never dimmer than `RAY_DIMMEST` nor brighter than 1. The first follows `RAY_START`.
 */
const RAY_START = 0.5
const RAY_STEP = 0.3
const RAY_DIMMEST = 0.08

/**
 * Where down a ray its brightness is set, 0 at the top to 1 at the bottom, and how much
 * of the ray's own brightness it has there: clear at the top, strongest low down, and
 * clear again at the very bottom.
 */
export const RAY_STOPS = [[0, 0], [0.72, 0.5], [0.9, 1], [1, 0]]

/** How long and how tall a curtain is, in meters, and how many strips it is folded from. */
export const CURTAIN_LENGTH = 3600
export const CURTAIN_HEIGHT = 700
export const CURTAIN_STRIPS = 60

/**
 * The curtains: the color of each, which way it lies from the eye in radians (0 is north,
 * positive toward the east), how far off it hangs and how high its middle is, in meters.
 */
export const CURTAINS = Object.freeze([
  { color: '#58ffa0', turn: 0.2, far: 2300, lift: 900 },
  { color: '#7affd0', turn: -0.5, far: 2600, lift: 1150 },
  { color: '#b07aff', turn: 0.9, far: 2800, lift: 1400 },
])

/**
 * A curtain's folds: two waves along its length, each with how many radians it runs
 * through from end to end, how many radians each curtain is on from the last, and how
 * far it throws the curtain toward or away from the eye, in meters.
 */
const FOLDS = Object.freeze([
  { turns: 9, apart: 2, depth: 220 },
  { turns: 23, apart: 1, depth: 60 },
])

/** How fast the rays slide along the curtains, in curtain lengths a second. */
export const RAY_SLIDE = 0.004

/**
 * A curtain's brightness, as a share of the aurora's: `GLOW_MIDDLE`, with a slow swell
 * and a quicker shimmer added. Each has how far it swings either way, how fast in
 * radians a second, and how many radians each curtain is on from the last.
 */
const GLOW_MIDDLE = 0.35
const SWELL = Object.freeze({ swing: 0.3, rate: 0.23, apart: 2.1 })
const SHIMMER = Object.freeze({ swing: 0.15, rate: 0.7, apart: 1 })

/** An aurora fainter than this, 0–1, is not drawn. */
export const AURORA_SHOWS_FROM = 0.01

/**
 * The aurora is seen poleward of this latitude, 0 at the equator to 1 at a pole, and
 * gains `LATITUDE_GAIN` of its brightness for each unit beyond, until it is full. Night
 * counts cubed, so dusk shows none.
 */
export const AURORA_FROM_LATITUDE = 0.62
const LATITUDE_GAIN = 3.2
const NIGHT_POWER = 3

/**
 * The aurora is as bright as it gets from this latitude to the pole: where the gain has
 * brought it to 1, `AURORA_FROM_LATITUDE + 1 / LATITUDE_GAIN`, which is 0.9325. Left to
 * run on, the gain would give 1.216 at a pole, more light than a curtain has.
 */
export const AURORA_FULL_FROM_LATITUDE = AURORA_FROM_LATITUDE + 1 / LATITUDE_GAIN

/**
 * How bright the aurora is: on clear nights, toward the poles.
 *
 * @param {number} day - How much it is day, 0–1.
 * @param {number} cover - How much of the sky cloud hides, 0–1.
 * @param {number} latitude - 0 at the equator to 1 at a pole.
 * @param {boolean} hidden - True under a roof or under ground.
 * @returns {number} 0 for none to 1, which it is on a cloudless night from
 *   `AURORA_FULL_FROM_LATITUDE` to the pole.
 */
export function auroraStrength(day, cover, latitude, hidden) {
  return hidden
    ? 0
    : (1 - day) ** NIGHT_POWER * (1 - cover)
      * Math.min(1, Math.max(0, latitude - AURORA_FROM_LATITUDE) * LATITUDE_GAIN)
}

/**
 * How bright each ray of the painted curtain is.
 *
 * @returns {number[]} One brightness, `RAY_DIMMEST` to 1, for each of the `RAYS`, from
 *   one end of the curtain to the other.
 */
export function rayGlows() {
  const rng = mulberry32(RAY_SEED)
  let glow = RAY_START

  return Array.from({ length: RAYS }, () => {
    glow = Math.min(1, Math.max(RAY_DIMMEST, glow + (rng() - 0.5) * RAY_STEP))

    return glow
  })
}

/**
 * How far a point of a curtain is folded out of the flat.
 *
 * @param {number} along - Where along the curtain, -0.5 at one end to 0.5 at the other.
 * @param {number} index - Which curtain, counted from 0.
 * @returns {number} How far toward the eye, in meters; away when negative.
 */
export function curtainFold(along, index) {
  return Math.sin(along * FOLDS[0].turns + index * FOLDS[0].apart) * FOLDS[0].depth
    + Math.sin(along * FOLDS[1].turns + index * FOLDS[1].apart) * FOLDS[1].depth
}

/**
 * Where a curtain hangs.
 *
 * @param {number} index - Which curtain, counted from 0.
 * @returns {{ x: number, y: number, z: number, turn: number }} Its middle, in meters from
 *   the eye (east, up, south), and how far it is turned about the upright axis, in
 *   radians, so that it lies across the line of sight.
 */
export function curtainPlace(index) {
  const { turn, far, lift } = CURTAINS[index]

  return { x: Math.sin(turn) * far, y: lift, z: -Math.cos(turn) * far, turn: -turn }
}

/**
 * How bright a curtain is at a moment.
 *
 * @param {number} strength - How bright the aurora is, from `auroraStrength`.
 * @param {number} seconds - The time, in seconds.
 * @param {number} index - Which curtain, counted from 0.
 * @returns {number} How much of its light the curtain adds to the picture; never below 0.
 */
export function curtainGlow(strength, seconds, index) {
  const swell = SWELL.swing * Math.sin(seconds * SWELL.rate + index * SWELL.apart)
  const shimmer = SHIMMER.swing * Math.sin(seconds * SHIMMER.rate + index * SHIMMER.apart)

  // The swell and the shimmer together swing wider than the middle brightness. A curtain
  // is added to the picture, so a brightness below nothing would take light out of the sky.
  return strength * Math.max(0, GLOW_MIDDLE + swell + shimmer)
}
