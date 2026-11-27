// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { groundCycles } from './map-scale.mjs'
import { NECK_REACH_TILES, PASS_NECK_TILES, neckAt } from './passes.mjs'
import { FOOT_NOISE } from './ranges.mjs'
import { halfWidthAlong, measureSpine } from './spines.mjs'

/**
 * @typedef {object} RangeField
 * @property {Float32Array} height - How far into a range each tile lies: 1 on the crest,
 *   0 at the range's foot, below 0 beyond it; the foot is bent by noise, and round each
 *   pass the hills are cut back to its neck.
 * @property {Float32Array} width - How wide the neck of a pass lets the hills be at each
 *   tile, as a share of the farthest a pass cuts them back (`NECK_REACH_TILES`): under 1
 *   near a col, 1 elsewhere.
 * @property {Float32Array} near - How far into a range each tile would lie were no pass
 *   cutting it and its foot not bent: 1 on the crest, 0 at its full width, below 0
 *   beyond, measured out to `NEAR_REACH` half-widths from the crest and `1 - NEAR_REACH`
 *   farther off.
 */

/**
 * How far from its crest a range's nearness is measured, in its half-widths: three, two
 * beyond its foot, far enough for what keeps off a range (hill country) to fade in.
 */
export const NEAR_REACH = 3

/**
 * Measures how far into a range every tile lies. Where ranges cross, a tile takes the
 * range it lies deepest in. Round each pass the hills of every range are then held to
 * its neck (`passes.mjs`), narrowest at the col.
 *
 * @param {import('./ranges.mjs').Range[]} ranges - The ranges, with their passes.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {RangeField} The field.
 */
export function rangeField(ranges, size, seed) {
  const height = new Float32Array(size * size).fill(-1)
  const width = new Float32Array(size * size).fill(1)
  const near = new Float32Array(size * size).fill(1 - NEAR_REACH)
  const cycles = groundCycles(FOOT_NOISE.cycles, size)
  const foot = (/** @type {number} */ x, /** @type {number} */ y) =>
    FOOT_NOISE.weight * fbm(x / size, y / size, cycles, FOOT_NOISE.octaves, seed + 9500)

  for (const { spine } of ranges) {
    const widest = Math.max(...spine.halfWidths) * NEAR_REACH
    const { value } = measureSpine(spine, size, widest,
      (distance, s) => 1 - distance / halfWidthAlong(spine, s))

    for (let i = 0; i < height.length; i++) {
      if (value[i] !== -Infinity) {
        const x = i % size

        near[i] = Math.max(near[i], value[i])
        height[i] = Math.max(height[i], value[i] + foot(x, (i - x) / size))
      }
    }
  }

  for (const pass of ranges.flatMap((range) => range.passes)) {
    const cx = Math.round(pass.x)
    const cy = Math.round(pass.y)

    for (let ty = cy - NECK_REACH_TILES; ty <= cy + NECK_REACH_TILES; ty++) {
      for (let tx = cx - NECK_REACH_TILES; tx <= cx + NECK_REACH_TILES; tx++) {
        const x = wrapIndex(tx, size)
        const y = wrapIndex(ty, size)
        const i = y * size + x
        const neck = neckAt(pass, x + 0.5, y + 0.5, size)

        if (neck.half !== Infinity) {
          // The foot's noise is laid in the neck by how narrow the neck is against the
          // range, so it bends the neck's sides a little and neither closes nor breaks it.
          const held = 1 - neck.across / neck.half + foot(x, y) * PASS_NECK_TILES / neck.half

          height[i] = Math.min(height[i], held)
          width[i] = Math.min(width[i], neck.half / NECK_REACH_TILES)
        }
      }
    }
  }

  return { height, width, near }
}
