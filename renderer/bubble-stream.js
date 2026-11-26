// @ts-check

// The plain rule of a diver's bubbles: when one is breathed out, how it rises and when it
// is gone. `bubbles.js` draws them. It imports only plain rules, by relative paths, so this
// file loads under Node and the rule can be tested there.
// `native/rules/src/bubble_stream/` is the same rule in Rust.

import { nearestCopy } from '../shared/wrap.mjs'
import { frameLength } from './frame-step.js'

/** Most bubbles in the water at once. */
export const BUBBLE_COUNT = 28

/** Color of a bubble, how rough it is to light and how much of what is behind it it hides. */
export const BUBBLE_COLOR = '#dff4ff'
export const BUBBLE_ROUGHNESS = 0.1
export const BUBBLE_OPACITY = 0.55

/** A spent bubble waits this far above mean sea level, in meters: out of the water. */
const WAITING_ABOVE = 1

/** A bubble leaves the head within this distance across and along, in meters. */
const MOUTH_SPREAD = 0.2

/** A draw from 0 to 1 is centered on zero by taking this away. */
const HALF = 0.5

/** A bubble's radius as it leaves, in meters: from this, by up to the next. */
const SMALLEST_RADIUS = 0.02
const RADIUS_RANGE = 0.035

/** Where in its wobble a bubble starts, in radians: up to this, about a whole turn. */
const SWAY_RANGE = 6

/**
 * Breath comes out in bursts of `BURST` bubbles, `WITHIN_BURST` seconds apart, with a
 * pause of `PAUSE` seconds and up to one more between bursts: a breath out every two
 * seconds or so, as a diver at rest breathes.
 */
const BURST = 5
const WITHIN_BURST = 0.09
const PAUSE = 1.6

/** A bubble is gone once it is within this of the surface, in meters. */
const GONE_BELOW_SURFACE = 0.05

/**
 * How fast a bubble rises, in meters per second: `RISE`, and more by its radius times
 * `RISE_PER_RADIUS`, so larger bubbles rise faster.
 */
const RISE = 0.9
const RISE_PER_RADIUS = 12

/** How fast a bubble's wobble runs, in radians per second, and how far to each side, in meters. */
const SWAY_RATE = 5
const SWAY_REACH = 0.06

/** The wobble along runs at this share of the wobble across, so the path is not a circle. */
const SWAY_ALONG = 0.8

/**
 * A bubble swells as the water's weight comes off it: its radius is multiplied by one
 * plus `SWELL_PER_METER` for every meter it stands above a point `SWELL_FROM_BELOW`
 * meters under the diver's head.
 */
const SWELL_PER_METER = 0.03
const SWELL_FROM_BELOW = 8

/**
 * @typedef {object} ShownBubble
 * @property {number} x - Where the bubble is, in meters east.
 * @property {number} y - Its height, in meters.
 * @property {number} z - Where it is, in meters south.
 * @property {number} radius - Its radius, in meters: 0 for one that is not in the water.
 */

/**
 * Creates the bubbles a diver breathes out: each leaves the diver's head, wobbles its
 * way up, swelling as it rises, and is gone when it reaches the surface.
 *
 * @param {number} surface - Height of mean sea level, in meters.
 * @param {(x: number, z: number) => number} riseAt - How far the sea's surface stands
 *   above mean sea level at a point given in meters, at this moment, in meters
 *   (`Sea.riseAt` of `sea.js`): a bubble is gone where the surface is, not at the mean.
 * @param {() => number} random - A source of numbers from 0 up to but not 1, as
 *   `Math.random` is.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, y: number, z: number, diving: boolean) => ShownBubble[]}
 *   Call each frame with the frame's length in seconds (taken as `frameLength` takes
 *   it), the position of the diver's head, in meters, wrapped or not, and whether it is
 *   under the water. Gives every one of the `BUBBLE_COUNT`, in a fixed order, as it now
 *   shows, each at its copy nearest the diver.
 */
export function createBubbleStream(surface, riseAt, random, map) {
  const bubbles = Array.from({ length: BUBBLE_COUNT }, () =>
    ({ x: 0, y: surface + WAITING_ABOVE, z: 0, size: 0, sway: 0 }))
  /** @type {ShownBubble[]} */
  const shown = bubbles.map(() => ({ x: 0, y: 0, z: 0, radius: 0 }))
  let next = 0
  let breath = 0

  return (length, x, y, z, diving) => {
    const dt = frameLength(length)

    breath -= dt

    // Breath comes out in bursts of a few bubbles with a pause between. Out of the water
    // the breath is held ready, so the first bubble leaves as the head goes under.
    if (breath <= 0 && !diving) {
      breath = 0
    }
    else if (breath <= 0) {
      const bubble = bubbles[next % BUBBLE_COUNT]

      bubble.x = x + (random() - HALF) * MOUTH_SPREAD
      bubble.y = y
      bubble.z = z + (random() - HALF) * MOUTH_SPREAD
      bubble.size = SMALLEST_RADIUS + random() * RADIUS_RANGE
      bubble.sway = random() * SWAY_RANGE
      next++
      // The next bubble is due this long after this one was due, not after the frame
      // that found it, so a burst takes the same time whatever the frame's length. One
      // bubble leaves a frame: what is overdue by more than that is let go.
      breath = Math.max(0, breath + (next % BURST === 0 ? PAUSE + random() : WITHIN_BURST))
    }

    bubbles.forEach((bubble, index) => {
      bubble.x = nearestCopy(bubble.x, x, map.width)
      bubble.z = nearestCopy(bubble.z, z, map.depth)

      const alive = bubble.y < surface + riseAt(bubble.x, bubble.z) - GONE_BELOW_SURFACE

      if (alive) {
        bubble.y += (RISE + bubble.size * RISE_PER_RADIUS) * dt
        bubble.sway += dt * SWAY_RATE
      }

      Object.assign(shown[index], {
        x: bubble.x + Math.sin(bubble.sway) * SWAY_REACH,
        y: bubble.y,
        z: bubble.z + Math.cos(bubble.sway * SWAY_ALONG) * SWAY_REACH,
        radius: alive
          ? bubble.size * (1 + (bubble.y - y + SWELL_FROM_BELOW) * SWELL_PER_METER)
          : 0,
      })
    })

    return shown
  }
}
