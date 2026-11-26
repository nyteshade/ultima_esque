// @ts-check

// The plain rule of the dust kicked up by someone running over dry ground: when a puff
// rises, where, how large it is and how it swells, drifts and thins away.
// `dust-puffs.js` draws them. It imports only plain rules, by relative paths, so it loads
// under Node. `native/rules/src/dust_puffs.rs` is the same rule in Rust.

import { own } from '../shared/own.mjs'
import { nearestCopy } from '../shared/wrap.mjs'
import { frameLength } from './frame-step.js'

/** Most puffs in the air at once. */
export const PUFF_COUNT = 44

/** Speed above which feet raise dust, in meters a second: a run, not a walk. */
export const RUNNING = 12

/** How long a puff hangs before it has thinned to nothing, in seconds. */
export const PUFF_LIFE = 1.6

/**
 * Dry ground that throws up dust under running feet, and the color of the dust.
 *
 * @type {Readonly<Record<string, string>>}
 */
export const DUSTY = Object.freeze({
  desert: '#d8c59a',
  road: '#b59f7c',
  savanna: '#c2ad80',
  farmland: '#9c8362',
})

/** The ground must be drier than this, 0–1, to raise dust. */
export const DRY_ENOUGH = 0.6

/** Distance run between one puff and the next, in meters: a footfall. */
export const FOOTFALL = 1.5

/** How rough a puff is to light, and how much of what is behind it it hides, 0–1 each. */
export const PUFF_ROUGHNESS = 1
export const PUFF_OPACITY = 0.3

/** A puff rises within this distance of the runner, east to west and north to south, in meters. */
const SCATTER = 0.3

/** A draw from 0 to 1 is centered on zero by taking this away. */
const HALF = 0.5

/** How far above the ground a puff starts, in meters. */
const STARTS_ABOVE = 0.08

/** A puff's radius as it starts, in meters: from this, by up to the next. */
const SMALLEST = 0.24
const SIZE_RANGE = 0.2

/** How fast a puff drifts downwind and how fast it rises, in meters a second. */
const DRIFT = 0.5
const RISE = 0.3

/** A puff swells by this many times its starting radius over its life, before it thins. */
const SWELL = 2.2

/**
 * @typedef {object} ShownPuff
 * @property {number} x - Middle of the puff, in meters east.
 * @property {number} y - Its height, in meters.
 * @property {number} z - Its middle, in meters south.
 * @property {number} radius - Its radius now, in meters: 0 for one that has thinned away.
 * @property {string | undefined} color - The color of the dust it is made of, that of
 *   the ground it rose from: `undefined` for a puff that has never risen.
 */

/**
 * Creates the dust kicked up by someone running over dry ground: a small puff at each
 * footfall that swells, drifts downwind and thins away. Wet ground raises none.
 *
 * @param {(x: number, z: number) => number} groundAt - Ground height at a point, all in
 *   meters.
 * @param {{ x: number, z: number }} downwind - The way the wind blows, as a direction of
 *   length 1: its east and south parts.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 * @returns {(dt: number, x: number, z: number, terrain: string, speed: number,
 *   dry: number) => { raised: string | undefined, puffs: ShownPuff[] }} Call each frame
 *   with the frame's length in seconds (taken as `frameLength` takes it), where the
 *   runner is, in meters, wrapped or not, the terrain underfoot, their speed in meters a
 *   second (0 when not on foot) and how dry the ground is, 0–1. `raised` is the color of
 *   the dust on a frame that raises a puff, and `undefined` on any other; `puffs` is
 *   every one of the `PUFF_COUNT`, in a fixed order, as it now shows: each of its own
 *   color, and at its copy nearest the runner, so the dust follows a runner who crosses
 *   the map's seam.
 */
export function createDustRise(groundAt, downwind, map, random = Math.random) {
  const puffs = Array.from({ length: PUFF_COUNT }, () => ({
    x: 0, y: 0, z: 0, age: PUFF_LIFE, size: 0, color: /** @type {string | undefined} */ (undefined),
  }))
  /** @type {ShownPuff[]} */
  const shown = puffs.map(() => ({ x: 0, y: 0, z: 0, radius: 0, color: undefined }))
  let next = 0
  let stride = 0

  return (length, x, z, terrain, speed, dry) => {
    const dt = frameLength(length)
    const dust = own(DUSTY, terrain)
    /** @type {string | undefined} */
    let raised

    // Only a run raises dust, and only off ground with dust on it. A speed that is not a
    // finite number is no run: added to the stride it would stay there for good.
    if (dust && dry > DRY_ENOUGH && speed > RUNNING && Number.isFinite(speed)) {
      stride += speed * dt

      if (stride > FOOTFALL) {
        const puff = puffs[next++ % PUFF_COUNT]

        // What was run past the footfall counts toward the next, so the puffs are a
        // footfall apart whatever the frame's length. One puff rises a frame: a frame
        // that covers several footfalls (30 m a second for 0.1 s is two) lets the
        // others go, and keeps only what was run past the last of them.
        stride %= FOOTFALL
        raised = dust
        puff.color = dust
        puff.x = x + (random() - HALF) * SCATTER
        puff.z = z + (random() - HALF) * SCATTER
        puff.y = groundAt(puff.x, puff.z) + STARTS_ABOVE
        puff.age = 0
        puff.size = SMALLEST + random() * SIZE_RANGE
      }
    }

    puffs.forEach((puff, index) => {
      const alive = puff.age < PUFF_LIFE

      if (alive) {
        puff.age += dt
        puff.x = nearestCopy(puff.x, x, map.width) + downwind.x * DRIFT * dt
        puff.z = nearestCopy(puff.z, z, map.depth) + downwind.z * DRIFT * dt
        puff.y += RISE * dt
      }

      const done = Math.min(1, puff.age / PUFF_LIFE)

      // A puff swells quickly and then shrinks away, which stands in for thinning.
      Object.assign(shown[index], {
        x: puff.x,
        y: puff.y,
        z: puff.z,
        radius: alive ? puff.size * (1 + SWELL * done) * (1 - done * done) : 0,
        color: puff.color,
      })
    })

    return { raised, puffs: shown }
  }
}
