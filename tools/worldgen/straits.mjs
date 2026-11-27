// @ts-check

import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { groundCount } from './map-scale.mjs'
import { TILE, isWalkableLand, isWater } from './tiles.mjs'

/**
 * How many straits the reference map bridges (`map-scale.mjs`): ground at its real size,
 * so a larger map, with more narrow water between its islands, has more bridges.
 */
const BRIDGES = 40

/** The least distance between two bridges over straits, in tiles. */
const BRIDGES_APART = 6

/** The widest strait bridged, in tiles. */
const WIDEST_STRAIT = 3

/**
 * Bridges straits: one to three tiles of shallow water in a row with walkable land at
 * both ends and no land beside the middle tile. The middle tile becomes the bridge and
 * the rest of the gap is filled from the nearer bank, so every strait is one bridge
 * wide.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @returns {number} How many straits were bridged.
 */
export function bridgeStraits(grid, size, rng) {
  const at = (/** @type {number} */ x, /** @type {number} */ y) =>
    grid[wrapIndex(y, size) * size + wrapIndex(x, size)]
  const set = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ tile) => {
    grid[wrapIndex(y, size) * size + wrapIndex(x, size)] = tile
  }
  /** @type {Map<number, number[][]>} Bridge tile index → `[x, y, tile]` fills. */
  const straits = new Map()

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      for (const [sx, sy] of [[1, 0], [0, 1]]) {
        if (!isWalkableLand(at(x - sx, y - sy))) {
          continue
        }

        let gap = 0

        while (gap <= WIDEST_STRAIT && isWater(at(x + sx * gap, y + sy * gap))
          && at(x + sx * gap, y + sy * gap) !== TILE.OPEN_SEA) {
          gap++
        }

        const middle = Math.floor((gap - 1) / 2)
        const mx = x + sx * middle
        const my = y + sy * middle

        if (gap < 1 || gap > WIDEST_STRAIT || !isWalkableLand(at(x + sx * gap, y + sy * gap))
          || isWalkableLand(at(mx + sy, my + sx)) || isWalkableLand(at(mx - sy, my - sx))
          || !(isWater(at(mx + sy, my + sx)) || isWater(at(mx - sy, my - sx)))) {
          continue
        }

        const fills = []

        for (let step = 0; step < gap; step++) {
          if (step !== middle) {
            const bank = step < middle ? at(x - sx, y - sy) : at(x + sx * gap, y + sy * gap)

            fills.push([x + sx * step, y + sy * step, bank])
          }
        }

        straits.set(wrapIndex(my, size) * size + wrapIndex(mx, size), fills)
      }
    }
  }

  const candidates = [...straits.keys()].sort((a, b) => a - b)

  for (let i = candidates.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1))

    ;[candidates[i], candidates[j]] = [candidates[j], candidates[i]]
  }

  const wanted = groundCount(BRIDGES, size)
  /** @type {number[][]} */
  const built = []

  for (const key of candidates) {
    if (built.length >= wanted) {
      break
    }

    const x = key % size
    const y = (key - x) / size
    const clear = built.every(([bx, by]) => Math.hypot(
      nearestWrappedDelta(x, bx, size), nearestWrappedDelta(y, by, size),
    ) >= BRIDGES_APART)

    if (clear) {
      for (const [fx, fy, tile] of straits.get(key) ?? []) {
        set(fx, fy, tile)
      }

      set(x, y, TILE.BRIDGE)
      built.push([x, y])
    }
  }

  return built.length
}
