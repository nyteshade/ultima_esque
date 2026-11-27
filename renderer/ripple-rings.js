// @ts-check

// The plain rule of the rings that spread over the water: which are alive, how wide each
// has grown and how bright it still is. `ripples.js` draws them. It imports only plain
// rules, by relative paths, so this file loads under Node and the rule can be tested
// there. `native/rules/src/ripple_rings/` is the same rule in Rust.

import { nearestCopy } from '../shared/wrap.mjs'
import { frameLength } from './frame-step.js'

/** Most rings on the water at once. */
export const RING_COUNT = 72

/** How long a ring takes to spread out and fade, in seconds. */
export const RING_LIFE = 2.6

/**
 * How far above the sea's surface a ring's corners are set, in meters. Each corner sits
 * on the drawn surface where it is, and the ring's sides run straight between corners: a
 * side of the largest ring is about a meter long, and where it crosses a fold of the
 * surface's grid (two slopes of at most one in a hundred each) it cuts under the fold by
 * half its length times half the turn, 5 mm. A centimeter keeps the whole band above the
 * water.
 */
export const RING_LIFT = 0.01

/** The inner edge of a ring's band, as a share of its outer radius. */
export const RING_BAND = 0.9

/** How many straight sides a ring is drawn with. */
export const RING_SIDES = 28

/** The share of its full size a ring has when it starts, and the share it grows by. */
const STARTING_SHARE = 0.15
const GROWING_SHARE = 0.85

/** How bright a ring is as it starts: what it adds to each colour of the picture. */
const STARTING_GLOW = 0.3

/** The glow falls with the life left raised to this power, so a ring fades fastest at first. */
const FADING_POWER = 1.5

/**
 * @typedef {object} ShownRing
 * @property {number} x - Middle of the ring, in meters east.
 * @property {number} z - Middle of the ring, in meters south.
 * @property {number} radius - Its outer radius now, in meters.
 * @property {number} glow - How bright it is now: what it adds to each colour of the
 *   picture, 0 once it has faded.
 */

/**
 * How wide a ring has grown.
 *
 * @param {number} size - How far across the ring will be when it has spread out, in meters.
 * @param {number} spread - How much of its life the ring has had, 0–1.
 * @returns {number} Its outer radius, in meters.
 */
export function ringRadius(size, spread) {
  return size * (STARTING_SHARE + GROWING_SHARE * Math.sqrt(spread)) / 2
}

/**
 * How bright a ring still is.
 *
 * @param {number} spread - How much of its life the ring has had, 0–1.
 * @returns {number} What it adds to each colour of the picture, from 0.3 down to 0.
 */
export function ringGlow(spread) {
  return STARTING_GLOW * (1 - spread) ** FADING_POWER
}

/**
 * Creates the rings that spread over the water from anything moving in its surface.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {{ emit: (x: number, z: number, size: number) => void,
 *   update: (dt: number, x: number, z: number) => ShownRing[] }} `emit` starts a ring at
 *   a point, in meters, that will grow to about `size` meters across; when all are in use
 *   it takes the place of the oldest. `update` spreads and fades the rings by a frame of
 *   `dt` seconds (taken as `frameLength` takes it) round whoever is watching, at `x`
 *   meters east and `z` south, wrapped or not, and gives every one of the `RING_COUNT`,
 *   in a fixed order, as it now shows: each at its copy nearest the watcher, so the rings
 *   are not left a map behind when the watcher crosses the seam.
 */
export function createRippleRings(map) {
  const rings = Array.from({ length: RING_COUNT }, () => ({ x: 0, z: 0, size: 0, age: RING_LIFE }))
  /** @type {ShownRing[]} */
  const shown = rings.map(() => ({ x: 0, z: 0, radius: 0, glow: 0 }))
  let next = 0

  return {
    emit: (x, z, size) => {
      Object.assign(rings[next % RING_COUNT], { x, z, size, age: 0 })
      next++
    },
    update: (length, x, z) => {
      const dt = frameLength(length)

      rings.forEach((ring, index) => {
        ring.age = Math.min(RING_LIFE, ring.age + dt)
        ring.x = nearestCopy(ring.x, x, map.width)
        ring.z = nearestCopy(ring.z, z, map.depth)

        const spread = ring.age / RING_LIFE

        Object.assign(shown[index], {
          x: ring.x,
          z: ring.z,
          radius: ringRadius(ring.size, spread),
          glow: ringGlow(spread),
        })
      })

      return shown
    },
  }
}
