// @ts-check

// The plain rule of one small stand of wildflowers: how many stems, where each stands,
// how tall it is and how large its head. `flower-clump.js` makes the geometry from it. It
// imports only the seeded generator, by a relative path, so it loads under Node.
// `native/rules/src/grass/flower_clump.rs` is the same rule in Rust.

import { mulberry32 } from '../../shared/rng.mjs'

/** Flowers in one stand. */
export const FLOWERS = 5

/** Seed of the stand: every stand of flowers in the world is a copy of this one. */
export const FLOWER_SEED = 1234567

/** How far a stem is from the middle of the stand, in meters: from this, by up to the next. */
const STEM_NEAR = 0.06
const STEM_SPREAD = 0.22

/** How tall a stem is, in meters: from this, by up to the next. */
const STEM_SHORTEST = 0.3
const STEM_RANGE = 0.25

/** Half the width of a flower head, in meters: from this, by up to the next. */
const HEAD_SMALLEST = 0.05
const HEAD_RANGE = 0.03

/** Half the width of a stem at the ground, in meters. */
const STEM_HALF_WIDTH = 0.012

/** How far a head's petals rise above the top of the stem and hang below it, in head sizes. */
const PETAL_RISE = 1.5
const PETAL_HANG = 0.6

/**
 * How light the stem, the upper petals and the lower petals are. The heads are white or
 * lighter, so the clump's tint alone decides their color, and the stems are dark, so the
 * same tint leaves them looking like stems.
 */
const STEM_LIGHT = 0.22
const UPPER_LIGHT = 1.25
const LOWER_LIGHT = 1.0

/**
 * The two ways a head's petals lie across each other, as east and south parts, so the
 * head shows from every side.
 */
const CROSSED = [[1, 0], [0, 1]]

/**
 * Works out one small stand of wildflowers: a few thin stems, each topped by a flower
 * head made of two crossed petals. Each triangle is given once facing each way so that
 * both faces are drawn.
 *
 * @returns {import('./blade-clump-shape.js').ClumpShape} The stand, with its roots at
 *   height 0.
 */
export function flowerClumpShape() {
  const rng = mulberry32(FLOWER_SEED)
  /** @type {number[]} */
  const positions = []
  /** @type {number[]} */
  const colors = []
  /**
   * @param {number[][]} corners - Three corners as `[x, y, z]`.
   * @param {number} light - Brightness of the triangle.
   */
  const triangle = (corners, light) => {
    for (const [x, y, z] of [...corners, ...corners.toReversed()]) {
      positions.push(x, y, z)
      colors.push(light, light, light)
    }
  }

  for (let flower = 0; flower < FLOWERS; flower++) {
    const turn = rng() * Math.PI * 2
    const reach = STEM_NEAR + STEM_SPREAD * rng()
    const x = Math.cos(turn) * reach
    const z = Math.sin(turn) * reach
    const height = STEM_SHORTEST + STEM_RANGE * rng()
    const head = HEAD_SMALLEST + HEAD_RANGE * rng()

    triangle([[x - STEM_HALF_WIDTH, 0, z], [x + STEM_HALF_WIDTH, 0, z], [x, height, z]], STEM_LIGHT)

    for (const [dx, dz] of CROSSED) {
      triangle([
        [x - dx * head, height, z - dz * head],
        [x + dx * head, height, z + dz * head],
        [x, height + head * PETAL_RISE, z],
      ], UPPER_LIGHT)
      triangle([
        [x - dx * head, height, z - dz * head],
        [x + dx * head, height, z + dz * head],
        [x, height - head * PETAL_HANG, z],
      ], LOWER_LIGHT)
    }
  }

  return { positions, colors }
}
