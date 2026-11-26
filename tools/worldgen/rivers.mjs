// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { TILE, isWater } from './tiles.mjs'

/** Rivers to try to start for every 256×256 tiles of map. */
const PER_256 = 9

/** Longest a river can run, in tiles. */
const REACH = 90

/** The eight ways a river can flow from one tile to the next. */
const STEPS = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]

/** How readily a river crosses each kind of ground. Ground not listed turns it aside. */
const COST = new Map([
  [TILE.RIVER, 0.3],
  [TILE.FEN, 0.6],
  [TILE.MEADOW, 1],
  [TILE.HEATH, 1],
  [TILE.WOODLAND, 1],
  [TILE.JUNGLE, 1],
  [TILE.SAVANNA, 1.2],
  [TILE.TAIGA, 1.2],
  [TILE.TUNDRA, 1.4],
  [TILE.DESERT, 2.5],
])

/**
 * Carves rivers into a painted map.
 *
 * Each river rises at the foot of the hills, well inland, and finds its way to the
 * nearest sea or lake over low ground. It meanders, keeps clear of settlements, and joins
 * any river it meets instead of running beside it.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {number} How many river tiles were carved.
 */
export function carveRivers(grid, size, seed) {
  const rng = mulberry32(seed + 8800)
  const at = (/** @type {number} */ x, /** @type {number} */ y) =>
    grid[wrapIndex(y, size) * size + wrapIndex(x, size)]
  const rough = new Float32Array(size * size)
  const springs = []
  let carved = 0

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const bumps = fbm(x / size, y / size, Math.round(size / 10), 3, seed + 8900)
      let hills = false
      let coast = false

      rough[y * size + x] = 1.4 + 1.2 * bumps

      for (let dy = -6; dy <= 6; dy += 2) {
        for (let dx = -6; dx <= 6; dx += 2) {
          const tile = at(x + dx, y + dy)

          hills ||= Math.abs(dx) <= 2 && Math.abs(dy) <= 2
            && (tile === TILE.DOWNS || tile === TILE.CRAGS)
          coast ||= isWater(tile)
        }
      }

      if (hills && !coast && COST.has(grid[y * size + x])) {
        springs.push([x, y])
      }
    }
  }

  const wanted = Math.round(PER_256 * (size / 256) ** 2)
  /** @type {number[][]} */
  const begun = []

  for (let tries = 0; tries < wanted * 30 && begun.length < wanted && springs.length > 0; tries++) {
    const [sx, sy] = springs[Math.floor(rng() * springs.length)]
    const apart = begun.every(([bx, by]) => Math.hypot(
      nearestWrappedDelta(sx, bx, size),
      nearestWrappedDelta(sy, by, size),
    ) > 18)

    if (!apart) {
      continue
    }

    const from = sy * size + sx
    const best = new Map([[from, 0]])
    const cameFrom = new Map()
    /** @type {number[][]} */
    const buckets = [[from]]
    let mouth = -1

    for (let cost = 0; cost < buckets.length && cost < REACH * 12 && mouth < 0; cost++) {
      for (const here of buckets[cost] ?? []) {
        if ((best.get(here) ?? Infinity) * 4 < cost) {
          continue
        }

        if (isWater(grid[here]) || (grid[here] === TILE.RIVER && here !== from)) {
          mouth = here
          break
        }

        const x = here % size
        const y = (here - x) / size

        for (const [dx, dy] of STEPS) {
          const next = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)
          const ground = isWater(grid[next]) ? 0.5 : COST.get(grid[next])

          if (ground === undefined) {
            continue
          }

          const total = (best.get(here) ?? 0) + ground * Math.hypot(dx, dy) * rough[next]

          if (total < (best.get(next) ?? Infinity)) {
            best.set(next, total)
            cameFrom.set(next, here)
            buckets[Math.round(total * 4)] ??= []
            buckets[Math.round(total * 4)].push(next)
          }
        }
      }
    }

    if (mouth < 0) {
      continue
    }

    begun.push([sx, sy])

    for (let tile = cameFrom.get(mouth); tile !== undefined; tile = cameFrom.get(tile)) {
      const before = cameFrom.get(tile)

      if (COST.has(grid[tile]) && grid[tile] !== TILE.RIVER) {
        grid[tile] = TILE.RIVER
        carved++
      }

      if (before !== undefined && tile % size !== before % size
        && Math.floor(tile / size) !== Math.floor(before / size)) {
        const corner = Math.floor(tile / size) * size + before % size

        if (COST.has(grid[corner]) && grid[corner] !== TILE.RIVER) {
          grid[corner] = TILE.RIVER
          carved++
        }
      }
    }
  }

  return carved
}
