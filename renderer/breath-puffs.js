// @ts-check

// The plain rule of the breath that shows in cold air: when a puff is breathed out, how
// it drifts, swells and thins away. `breath.js` draws the puffs. It imports only plain
// rules, by relative paths, so this file loads under Node and the rule can be tested
// there. `native/rules/src/breath.rs` is the same rule in Rust.

import { nearestCopy } from '../shared/wrap.mjs'
import { frameLength } from './frame-step.js'

/** Most puffs of breath in the air at once. */
export const PUFF_COUNT = 8

/** How long a puff hangs before it has thinned to nothing, in seconds. */
export const PUFF_LIFE = 1.8

/** Color of a puff, how rough it is to light and how much of what is behind it it hides. */
export const PUFF_COLOR = '#f2f6fa'
export const PUFF_ROUGHNESS = 1
export const PUFF_OPACITY = 0.22

/** Breaths out in a second by someone standing still, and how many more at a full run. */
const BREATHS_AT_REST = 0.35
const BREATHS_WITH_EFFORT = 0.9

/** How far in front of the head a puff starts, and how far below the mouth, in meters. */
const AHEAD_OF_FACE = 0.22
const BELOW_MOUTH = 0.06

/** How fast a puff leaves the mouth, the way the body faces, in meters per second. */
const BLOWN = 0.35

/** How fast a puff rises, in meters per second. */
const RISE = 0.18

/** The share of its speed forward a puff loses in a second. */
const SLOWING = 1.5

/** A puff's radius as it leaves the mouth, and how much it would gain in its life, in meters. */
const FIRST_RADIUS = 0.05
const SWELL = 0.2

/**
 * @typedef {object} ShownPuff
 * @property {number} x - Where the puff is, in meters east.
 * @property {number} y - Its height, in meters.
 * @property {number} z - Where it is, in meters south.
 * @property {number} radius - Its radius, in meters: 0 for one that has thinned away.
 */

/**
 * How large a puff is.
 *
 * @param {number} done - How much of its life the puff has had, 0–1.
 * @returns {number} Its radius, in meters: it swells as it leaves and thins to nothing.
 */
export function puffRadius(done) {
  return (FIRST_RADIUS + SWELL * done) * (1 - done * done)
}

/**
 * Creates the breath that shows in cold air: a small white puff in front of the face at
 * every breath out, which swells, rises a little and is gone. Running makes the breaths
 * come faster.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, y: number, z: number, turn: number, cold: boolean,
 *   effort: number) => ShownPuff[]} Call each frame with the frame's length in seconds
 *   (taken as `frameLength` takes it), where the mouth is, in meters, wrapped or not,
 *   which way the body faces, in radians, whether the air is cold enough to show breath,
 *   and how hard the avatar is working, 0–1. Gives every one of the `PUFF_COUNT`, in a
 *   fixed order, as it now shows, each at its copy nearest the mouth.
 */
export function createBreathPuffs(map) {
  const puffs = Array.from({ length: PUFF_COUNT }, () =>
    ({ x: 0, y: 0, z: 0, age: PUFF_LIFE, vx: 0, vz: 0 }))
  /** @type {ShownPuff[]} */
  const shown = puffs.map(() => ({ x: 0, y: 0, z: 0, radius: 0 }))
  let next = 0
  let lungs = 1

  return (length, x, y, z, turn, cold, effort) => {
    const dt = frameLength(length)
    const breathed = dt * (BREATHS_AT_REST + BREATHS_WITH_EFFORT * effort)

    // Only breath that is a finite amount, and breathed out, empties the lungs: anything
    // else added in would stay there for good.
    if (breathed > 0 && Number.isFinite(breathed)) {
      lungs -= breathed
    }

    // In warm air a breath that is due is held ready, so the first cold frame shows one.
    if (lungs <= 0 && !cold) {
      lungs = 0
    }
    else if (lungs <= 0) {
      const puff = puffs[next++ % PUFF_COUNT]

      // The next breath is due one breath after this one was due, not after the frame
      // that found it, so breaths come evenly whatever the frame's length. One puff
      // leaves a frame: what is overdue by more than that is let go.
      lungs = Math.max(0, lungs + 1)
      puff.x = x + Math.sin(turn) * AHEAD_OF_FACE
      puff.y = y - BELOW_MOUTH
      puff.z = z + Math.cos(turn) * AHEAD_OF_FACE
      puff.vx = Math.sin(turn) * BLOWN
      puff.vz = Math.cos(turn) * BLOWN
      puff.age = 0
    }

    puffs.forEach((puff, index) => {
      const alive = puff.age < PUFF_LIFE

      if (alive) {
        // The most a puff can lose of its speed is all of it: it stops, and is never
        // sent back toward the mouth.
        const kept = Math.max(0, 1 - dt * SLOWING)

        puff.age += dt
        puff.x = nearestCopy(puff.x, x, map.width) + puff.vx * dt
        puff.z = nearestCopy(puff.z, z, map.depth) + puff.vz * dt
        puff.y += RISE * dt
        puff.vx *= kept
        puff.vz *= kept
      }

      Object.assign(shown[index], {
        x: puff.x,
        y: puff.y,
        z: puff.z,
        radius: alive ? puffRadius(Math.min(1, puff.age / PUFF_LIFE)) : 0,
      })
    })

    return shown
  }
}
