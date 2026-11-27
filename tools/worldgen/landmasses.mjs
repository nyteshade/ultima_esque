// @ts-check

import { wrapIndex } from '../../shared/wrap.mjs'
import { TILE, isWater } from './tiles.mjs'

/**
 * Tells the regions of a map apart: every tile that is inside is given the number of the
 * region it is part of, inside joined to inside edge to edge, over the map's seams.
 *
 * @param {(i: number) => boolean} inside - Asked of each tile's index.
 * @param {number} size - Map width and height, in tiles.
 * @returns {{ label: Int32Array, largest: number, sizes: number[] }} Each tile's region,
 *   from 0, or -1 outside; the number of the largest; and how many tiles each has.
 */
function regions(inside, size) {
  const label = new Int32Array(size * size).fill(-1)
  /** @type {number[]} */
  const sizes = []

  for (let start = 0; start < size * size; start++) {
    if (label[start] >= 0 || !inside(start)) {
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
        if (label[next] < 0 && inside(next)) {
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
  return regions((i) => !isWater(grid[i]) || grid[i] === TILE.BRIDGE, size)
}

/**
 * Tells the sea from the lakes: the sea is the largest body of water, which all the
 * coasts of the world share; every other body of water is a lake, closed in by land.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @returns {Uint8Array} 1 for every tile of the sea, 0 elsewhere.
 */
export function theSea(grid, size) {
  const { label, largest } = regions((i) => isWater(grid[i]), size)

  return Uint8Array.from(label, (body) => (body === largest ? 1 : 0))
}
