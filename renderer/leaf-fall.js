// @ts-check

// The plain rule of the leaves that come down in woodland: when one lets go, where, how
// it turns and sideslips as it drops, and how long it lies where it lands.
// `falling-leaves.js` draws them. It imports only plain rules, by relative paths, so this
// file loads under Node and the rule can be tested there.
// `native/rules/src/falling_leaves.rs` is the same rule in Rust.

import { nearestCopy } from '../shared/wrap.mjs'
import { frameLength } from './frame-step.js'

/** Most leaves in the air at once. */
export const LEAF_COUNT = 36

/** How far round the avatar leaves fall, in meters. */
export const LEAF_REACH = 14

/** Country with trees to lose leaves from. */
export const WOODED = Object.freeze(['forest', 'jungle', 'taiga'])

/** Leaves that fall are mostly the ones that have turned. Leaf `n` is of shade `n % 5`. */
export const LEAF_SHADES = Object.freeze(['#c9a93a', '#b5783a', '#9aa83e', '#d6b848', '#8a6a2e'])

/** A leaf's length and width, in meters, and how rough it is to light, 0–1. */
export const LEAF_SIZE = Object.freeze([0.19, 0.12])
export const LEAF_ROUGHNESS = 0.9

/** Where a leaf that is not in the air or on the ground is kept, in meters up: out of sight. */
export const LEAF_AWAY = -1e3

/**
 * Leaves start staggered: leaf `n` starts `n * SPIN_STAGGER` radians round and waits
 * `n * WAIT_STAGGER` seconds of waiting before it first lets go.
 */
const SPIN_STAGGER = 1.3
const WAIT_STAGGER = 0.4

/**
 * The longest a leaf waits between one fall and the next, in seconds of waiting: the
 * span the first waits are staggered over, `LEAF_COUNT * WAIT_STAGGER` = 14.4. Once a
 * leaf has lain its time it waits again for a draw from 0 up to this, so the later waits
 * are spread as the first ones are (evenly, 7.2 on average against the first ones' 7.0)
 * and run down at the same rate, which the wind quickens. With a fall of 5 to 11 m at
 * 0.9 m a second (8.9 s on average) and `LIES_FOR` on the ground, a leaf is in sight for
 * 11.4 s of every 11.4 + 7.2 / 0.25 = 40.2 s in still air, about 10 of the 36 at once,
 * and of every 11.4 + 7.2 / 2.45 = 14.3 s in the strongest wind, about 29 of them:
 * one here and there, and a steady fall.
 */
const LONGEST_WAIT = LEAF_COUNT * WAIT_STAGGER

/**
 * How fast a leaf's waiting runs down in woodland, against the clock: this in still air
 * and `WAIT_PER_WIND` more in the strongest wind.
 */
const WAIT_IN_STILL_AIR = 0.25
const WAIT_PER_WIND = 2.2

/** How far above the ground a leaf lets go, in meters: from this, by up to the next. */
const LETS_GO_FROM = 5
const LETS_GO_RANGE = 6

/** How far above the ground a landed leaf lies, in meters, so the ground does not hide it. */
const LIES_ABOVE = 0.03

/** How long a leaf lies where it landed, in seconds. */
const LIES_FOR = 2.5

/** How fast a leaf turns as it falls, in radians a second. */
const SPIN_RATE = 3.2

/**
 * How fast a leaf drops, in meters a second: `FALL` on average, faster and slower by
 * `FALL_SWING` as it turns, the swing running at `FALL_SWING_RATE` of the turning.
 */
const FALL = 0.9
const FALL_SWING = 0.3
const FALL_SWING_RATE = 0.7

/**
 * How fast a leaf drifts downwind, in meters a second: this in still air, and more by the
 * next in the strongest wind.
 */
const DRIFT_IN_STILL_AIR = 0.4
const DRIFT_PER_WIND = 3

/**
 * How fast a leaf sideslips, in meters a second, east and south, and how fast its slip
 * south runs against its turning.
 */
const SIDESLIP = 0.5
const SIDESLIP_SOUTH_RATE = 0.8

/** A falling leaf's turn about the upright runs at this share of its tumble. */
const YAW_SHARE = 0.6

/** A falling leaf rolls this far to each side, in radians. */
const ROLL_REACH = 0.8

/**
 * @typedef {object} ShownLeaf
 * @property {number} x - Where the leaf is, in meters east.
 * @property {number} y - Its height, in meters: `LEAF_AWAY` for one that is neither
 *   falling nor lying.
 * @property {number} z - Where it is, in meters south.
 * @property {number} pitch - How it is turned about the east axis, in radians.
 * @property {number} yaw - How it is turned about the upright axis, in radians.
 * @property {number} roll - How it is turned about the south axis, in radians. The three
 *   are applied in that order (three.js `Euler` order `XYZ`).
 */

/**
 * Creates the leaves that come down in woodland: one here and there in still air, a
 * steady fall when the wind gets up. Each turns and sideslips as it drops, drifts
 * downwind and lies where it lands for a moment before another takes its place.
 *
 * @param {(x: number, z: number) => number} groundAt - Ground height at a point, all in
 *   meters.
 * @param {{ x: number, z: number }} downwind - The way the wind blows, as a direction of
 *   length 1: its east and south parts.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 * @returns {(dt: number, x: number, z: number, terrain: string, wind: number) => ShownLeaf[]}
 *   Call each frame with the frame's length in seconds (taken as `frameLength` takes
 *   it), where the avatar is, in meters, wrapped or not, the terrain underfoot and how
 *   hard the wind is blowing, 0–1. Gives every one of the `LEAF_COUNT`, in a fixed
 *   order, as it now shows: each leaf in sight at its copy nearest the avatar, so the
 *   leaves follow an avatar that crosses the map's seam.
 */
export function createLeafFall(groundAt, downwind, map, random = Math.random) {
  const leaves = Array.from({ length: LEAF_COUNT }, (_, index) => ({
    x: 0,
    y: LEAF_AWAY,
    z: 0,
    floor: 0,
    spin: index * SPIN_STAGGER,
    wait: index * WAIT_STAGGER,
    live: false,
  }))
  /** @type {ShownLeaf[]} */
  const shown = leaves.map(() => ({ x: 0, y: LEAF_AWAY, z: 0, pitch: 0, yaw: 0, roll: 0 }))

  return (length, x, z, terrain, wind) => {
    const dt = frameLength(length)
    const wooded = WOODED.includes(terrain)

    leaves.forEach((leaf, index) => {
      if (leaf.live) {
        leaf.x = nearestCopy(leaf.x, x, map.width)
        leaf.z = nearestCopy(leaf.z, z, map.depth)
      }

      if (!leaf.live) {
        leaf.wait -= dt * (wooded ? WAIT_IN_STILL_AIR + wind * WAIT_PER_WIND : 0)

        // A leaf lets go only in woodland: one whose wait is over elsewhere hangs on until
        // the avatar is among trees again.
        if (wooded && leaf.wait <= 0) {
          leaf.x = x + (random() * 2 - 1) * LEAF_REACH
          leaf.z = z + (random() * 2 - 1) * LEAF_REACH
          leaf.floor = groundAt(leaf.x, leaf.z) + LIES_ABOVE
          leaf.y = leaf.floor + LETS_GO_FROM + random() * LETS_GO_RANGE
          leaf.live = true
          leaf.wait = LIES_FOR
        }
      }
      else if (leaf.y > leaf.floor) {
        const drift = DRIFT_IN_STILL_AIR + wind * DRIFT_PER_WIND

        leaf.spin += dt * SPIN_RATE
        leaf.y = Math.max(
          leaf.floor,
          leaf.y - (FALL + FALL_SWING * Math.sin(leaf.spin * FALL_SWING_RATE)) * dt,
        )
        leaf.x += (downwind.x * drift + Math.sin(leaf.spin) * SIDESLIP) * dt
        leaf.z += (downwind.z * drift + Math.cos(leaf.spin * SIDESLIP_SOUTH_RATE) * SIDESLIP) * dt
      }
      else {
        // Landed: it lies flat a while, then is forgotten, and waits its turn to fall
        // again as it waited for its first.
        leaf.wait -= dt

        if (leaf.wait <= 0) {
          leaf.live = false
          leaf.wait = random() * LONGEST_WAIT
        }
      }

      const landed = leaf.y <= leaf.floor

      Object.assign(shown[index], {
        x: leaf.x,
        y: leaf.live ? leaf.y : LEAF_AWAY,
        z: leaf.z,
        pitch: landed ? -Math.PI / 2 : leaf.spin,
        yaw: landed ? 0 : leaf.spin * YAW_SHARE,
        roll: landed ? leaf.spin : Math.sin(leaf.spin) * ROLL_REACH,
      })
    })

    return shown
  }
}
