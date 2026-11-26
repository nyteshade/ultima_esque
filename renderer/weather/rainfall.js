// @ts-check

// The plain rule of rain, snow and blown dust: what falls, how much of it, where each
// drop is and how it moves. `precipitation.js` draws them.
// `native/rules/src/weather/rainfall/` is the same rule in Rust.

import { mulberry32 } from '../../shared/rng.mjs'
import { wrapCoord } from '../../shared/wrap.mjs'
import { frameLength } from '../frame-step.js'
import { DOWNWIND } from './wind.js'

/** Most drops or flakes in the air at once. */
export const DROP_COUNT = 2600

/** Half the width of the box around the eye that precipitation falls in, in meters. */
export const FALL_REACH = 24

/** How tall that box is, in meters. */
export const FALL_HEIGHT = 26

/** How much of the box's height lies below the eye. */
export const FALL_BELOW_EYE = 0.35

/** Seed the drops' first places in the box are drawn from. */
export const DROP_SEED = 60606

/**
 * How rain, snow and blown dust each look and move. Sizes are in meters and speeds in
 * meters a second: `speed` is the fall, `drift` a side-to-side wander and `gust` how fast
 * a full wind carries it sideways. `opacity` is how much of what is behind it it hides.
 */
export const FALL_KINDS = Object.freeze({
  rain: {
    width: 0.012, length: 0.55, speed: 21, drift: 0, gust: 0, color: '#c9d6e4', opacity: 0.45,
  },
  snow: {
    width: 0.052, length: 0.052, speed: 1.5, drift: 0.9, gust: 0, color: '#ffffff', opacity: 0.95,
  },
  dust: {
    width: 0.5, length: 0.025, speed: 0.35, drift: 1.4, gust: 13, color: '#f2e6c4', opacity: 0.32,
  },
})

/** A full wind carries a drop sideways at this share of the speed it falls at. */
export const WIND_SLANT = 0.35

/**
 * A streak's top leans upwind by this many radians under a full wind blowing straight
 * across the view.
 */
export const STREAK_LEAN = 0.35

/** How fast the side-to-side wander swings, in radians a second; each drop is a radian on. */
const WANDER_RATE = 0.9

/**
 * Drops fall at five speeds, so they do not come down in sheets: the slowest at this
 * share of the kind's speed, each of the others this much faster than the one before.
 */
const SLOWEST = 0.8
const FASTER_BY = 0.1
const SPEEDS = 5

/** A drop nearer the eye than this, in meters, is drawn smaller in proportion, so none looms. */
export const FULL_SIZE_FROM = 5

/** Sand in the air above this, 0–1, shows as blown dust where no snow falls. */
export const DUST_SHOWS_FROM = 0.02

/** How many numbers `shown` holds for each drop: x, y, z and its size. */
export const SHOWN_STRIDE = 4

/**
 * What is falling and how hard, from the weather and the place.
 *
 * @param {number} fall - How hard rain or snow is coming down, 0–1.
 * @param {number} dust - How much blown sand is in the air, 0–1.
 * @param {boolean} freezing - Whether it is cold enough to snow.
 * @param {boolean} hidden - Whether the sky is out of sight, under a roof or under ground.
 * @returns {{ kind: keyof typeof FALL_KINDS, amount: number }} What falls, and how hard,
 *   0–1. No sand blows where it is freezing.
 */
export function whatFalls(fall, dust, freezing, hidden) {
  const dusty = freezing ? 0 : dust

  return {
    kind: freezing ? 'snow' : dusty > DUST_SHOWS_FROM ? 'dust' : 'rain',
    amount: hidden ? 0 : Math.max(fall, dusty),
  }
}

/**
 * How many drops are in the air.
 *
 * @param {number} amount - How hard it is coming down, 0–1; clamped to that.
 * @returns {number} The count, 0 to `DROP_COUNT`; 0 for an amount that is not a number.
 */
export function dropCount(amount) {
  const count = Math.round(DROP_COUNT * Math.min(1, Math.max(0, amount)))

  // An amount that is not a number is no rain at all.
  return count > 0 ? count : 0
}

/**
 * How far a streak leans, seen by a camera turned `yaw`: each faces the camera and tilts
 * the way it is falling, its top upwind by as much of the wind as blows across the view.
 *
 * @param {number} yaw - The camera's turn about the upright axis, in radians.
 * @param {number} wind - How hard the wind is blowing, 0–1.
 * @returns {number} The lean about the line of sight, in radians.
 */
export function streakLean(yaw, wind) {
  const across = DOWNWIND.x * Math.cos(yaw) - DOWNWIND.z * Math.sin(yaw)

  return wind * STREAK_LEAN * across
}

/**
 * Creates falling rain, snow or dust in a box that follows the eye. A drop that falls out
 * of the box, or is left behind when the eye moves, wraps round to the other side, so
 * the box always looks evenly full.
 *
 * @returns {{ offsets: Float32Array, shown: Float64Array, update: (dt: number, x: number,
 *   y: number, z: number, kind: keyof typeof FALL_KINDS, amount: number, wind: number)
 *   => number }} `update` moves the drops by a frame of `dt` seconds, as `frameLength`
 *   takes it, for an eye at
 *   `x`, `y`, `z`, in meters; `amount` is how hard it is coming down and `wind` how hard
 *   it is blown sideways, both 0–1. It gives how many drops show, and fills `shown` for
 *   each of those with its place, in meters, and its size as a share of the kind's, 0–1.
 *   `offsets` is where every drop is in the box, three numbers each, in meters.
 */
export function createRainfall() {
  const rng = mulberry32(DROP_SEED)
  const offsets = new Float32Array(DROP_COUNT * 3)
  const shown = new Float64Array(DROP_COUNT * SHOWN_STRIDE)
  const span = FALL_REACH * 2

  for (let i = 0; i < DROP_COUNT; i++) {
    offsets.set([rng() * FALL_REACH * 2, rng() * FALL_HEIGHT, rng() * FALL_REACH * 2], i * 3)
  }

  // Time as the frames have counted it, in seconds: it stops while the picture does.
  let seconds = 0

  return {
    offsets,
    shown,
    update: (dt, x, y, z, kind, amount, wind) => {
      const look = FALL_KINDS[kind]
      const count = dropCount(amount)
      const step = frameLength(dt)

      seconds += step

      if (count === 0) {
        return 0
      }

      for (let i = 0; i < count; i++) {
        const o = i * 3
        const sway = look.drift * Math.sin(seconds * WANDER_RATE + i)
          + wind * look.speed * WIND_SLANT + wind * look.gust

        offsets[o + 1] = wrapCoord(
          offsets[o + 1] - look.speed * step * (SLOWEST + (i % SPEEDS) * FASTER_BY), FALL_HEIGHT,
        )
        offsets[o] = wrapCoord(offsets[o] + sway * DOWNWIND.x * step, span)
        offsets[o + 2] = wrapCoord(offsets[o + 2] + sway * DOWNWIND.z * step, span)

        const px = x - FALL_REACH + wrapCoord(offsets[o] - x, span)
        const py = y - FALL_HEIGHT * FALL_BELOW_EYE + wrapCoord(offsets[o + 1] - y, FALL_HEIGHT)
        const pz = z - FALL_REACH + wrapCoord(offsets[o + 2] - z, span)
        const dx = px - x
        const dy = py - y
        const dz = pz - z

        shown.set(
          [px, py, pz, Math.min(1, Math.sqrt(dx * dx + dy * dy + dz * dz) / FULL_SIZE_FROM)],
          i * SHOWN_STRIDE,
        )
      }

      return count
    },
  }
}
