// @ts-check

// The plain rule of one clump of grass blades: how many blades, where each is rooted, how
// tall it stands, how far it leans and how light it is from root to tip. `blade-clump.js`
// makes the geometry from it. It imports only the seeded generator, by a relative path,
// so it loads under Node. `native/rules/src/grass/blade_clump.rs` is the same rule in Rust.

import { mulberry32 } from '../../shared/rng.mjs'

/** Height of the tallest blade in a clump before scaling, in meters. */
export const BLADE_HEIGHT = 0.55

/**
 * Blades in one clump: fourteen, each narrow, where eight broad ones read as cut card up
 * close.
 */
export const BLADES = 14

/**
 * Width of a blade at its root, in meters: 4 cm, a broad blade of meadow grass with the
 * blades beside it it hides, where 7.5 cm was a leaf, not a blade.
 */
export const BLADE_WIDTH = 0.04

/** Seed of the clump: every clump of grass in the world is a copy of this one. */
export const BLADE_SEED = 8675309

/**
 * How far a blade's root is from the middle of the clump, in meters: from this, by up to
 * the next.
 */
const ROOT_NEAR = 0.04
const ROOT_SPREAD = 0.2

/** A blade's height as a share of `BLADE_HEIGHT`: from this, by up to the next. */
const SHORTEST = 0.55
const HEIGHT_RANGE = 0.45

/** How far a blade's tip leans out, as a share of its height: from this, by up to the next. */
const LEAN_LEAST = 0.2
const LEAN_RANGE = 0.3

/** How far up a blade its middle corners are, 0 at the root and 1 at the tip. */
const MIDDLE = 0.55

/** A blade narrows toward its tip: its width falls by this share of itself over its height. */
const TAPER = 0.75

/** How light a blade is at its root, and how much lighter at its tip. */
const ROOT_LIGHT = 0.38
const LIGHT_RANGE = 0.72

/** How light a whole blade is beside the others: from this, by up to `TONE_RANGE`. */
const TONE_LEAST = 0.85
const TONE_RANGE = 0.3

/** Numbers that place one corner: east, up, south. */
export const NUMBERS_PER_CORNER = 3

/**
 * @typedef {object} ClumpShape
 * @property {number[]} positions - Three numbers a corner: meters east, up and south of
 *   the clump's root. Every three corners are one triangle.
 * @property {number[]} colors - Three numbers a corner: how light it is, as red, green and
 *   blue, which the clump's tint is multiplied by.
 */

/**
 * Works out one clump of grass blades. Each blade is a narrow, curved strip of three
 * triangles, given once facing each way so that both faces are drawn.
 *
 * @returns {ClumpShape} The clump, with its roots at height 0.
 */
export function bladeClumpShape() {
  const rng = mulberry32(BLADE_SEED)
  /** @type {number[]} */
  const positions = []
  /** @type {number[]} */
  const colors = []

  for (let blade = 0; blade < BLADES; blade++) {
    const turn = (blade + rng()) / BLADES * Math.PI * 2
    const spread = ROOT_NEAR + ROOT_SPREAD * rng()
    const height = BLADE_HEIGHT * (SHORTEST + HEIGHT_RANGE * rng())
    const lean = height * (LEAN_LEAST + LEAN_RANGE * rng())
    const tone = TONE_LEAST + TONE_RANGE * rng()
    const dirX = Math.cos(turn)
    const dirZ = Math.sin(turn)
    const rootX = dirX * spread
    const rootZ = dirZ * spread
    const half = BLADE_WIDTH / 2
    const point = (/** @type {number} */ t, /** @type {number} */ side) => [
      rootX + dirX * lean * t * t - dirZ * half * side * (1 - TAPER * t),
      height * t,
      rootZ + dirZ * lean * t * t + dirX * half * side * (1 - TAPER * t),
      (ROOT_LIGHT + LIGHT_RANGE * t) * tone,
    ]
    const rootLeft = point(0, -1)
    const rootRight = point(0, 1)
    const midLeft = point(MIDDLE, -1)
    const midRight = point(MIDDLE, 1)
    const tip = point(1, 0)
    const front = [
      rootLeft, rootRight, midRight,
      rootLeft, midRight, midLeft,
      midLeft, midRight, tip,
    ]

    for (const [x, y, z, light] of [...front, ...front.toReversed()]) {
      positions.push(x, y, z)
      colors.push(light, light, light)
    }
  }

  return { positions, colors }
}
