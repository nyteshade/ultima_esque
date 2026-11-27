// @ts-check

import { wrapIndex } from '../../shared/wrap.mjs'
import { TILE, isWater } from './tiles.mjs'

/**
 * Tells the landmasses of a map apart: every tile of land is given the number of the
 * landmass it is part of, land being joined to land edge to edge or by a bridge, over
 * the map's seams.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @returns {{ label: Int32Array, largest: number, sizes: number[] }} Each tile's
 *   landmass, from 0, or -1 on water; the number of the largest; and how many tiles
 *   each has.
 */
export function landmasses(grid, size) {
  const label = new Int32Array(size * size).fill(-1)
  const ground = (/** @type {number} */ i) => !isWater(grid[i]) || grid[i] === TILE.BRIDGE
  /** @type {number[]} */
  const sizes = []

  for (let start = 0; start < size * size; start++) {
    if (label[start] >= 0 || !ground(start)) {
      continue
    }

    const id = sizes.length
    const stack = [start]
    let tiles = 0

    label[start] = id

    while (stack.length > 0) {
      const here = /** @type {number} */ (stack.pop())
      const x = here % size
      const y = (here - x) / size

      tiles++

      for (const next of [y * size + wrapIndex(x - 1, size), y * size + wrapIndex(x + 1, size),
        wrapIndex(y - 1, size) * size + x, wrapIndex(y + 1, size) * size + x]) {
        if (label[next] < 0 && ground(next)) {
          label[next] = id
          stack.push(next)
        }
      }
    }

    sizes.push(tiles)
  }

  const largest = sizes.indexOf(Math.max(...sizes))

  return { label, largest, sizes }
}
