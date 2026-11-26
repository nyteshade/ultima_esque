// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { TILE } from './tiles.mjs'

/** Kinds of place that roads run between. */
const LINKED = new Set(['town', 'village', 'castle', 'citadel'])

/** Farthest apart two places can be and still be joined by a road, in tiles. */
const REACH = 70

/** The eight moves a road can make from one tile to the next. */
const STEPS = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]

/** How hard each kind of ground is to build a road across. Ground not listed can't be. */
const COST = new Map([
  [TILE.ROAD, 0.35],
  [TILE.BRIDGE, 1],
  [TILE.MEADOW, 1],
  [TILE.HEATH, 1],
  [TILE.SAVANNA, 1],
  [TILE.FARMLAND, 2],
  [TILE.TUNDRA, 1.3],
  [TILE.DESERT, 1.5],
  [TILE.WOODLAND, 2.2],
  [TILE.TAIGA, 2.4],
  [TILE.SNOWFIELD, 2.6],
  [TILE.JUNGLE, 3.5],
  [TILE.FEN, 4],
  [TILE.RIVER, 7],
])

/**
 * Finds the cheapest route between two tiles over ground a road can cross, moving in
 * eight directions, by Dijkstra's search with a bucket queue.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @param {Float32Array} rough - How much harder than usual each tile is to cross.
 * @param {number} from - Index of the starting tile.
 * @param {number} to - Index of the tile to reach.
 * @returns {number[] | null} Tile indices from start to end, or `null` if there is no
 *   route within reach.
 */
function route(grid, size, rough, from, to) {
  const best = new Map([[from, 0]])
  const cameFrom = new Map()
  /** @type {number[][]} */
  const buckets = [[from]]
  const limit = REACH * 4.5

  for (let cost = 0; cost < buckets.length && cost < limit * 4; cost++) {
    for (const here of buckets[cost] ?? []) {
      if ((best.get(here) ?? Infinity) * 4 < cost) {
        continue
      }

      if (here === to) {
        const path = [to]

        while (cameFrom.has(path[path.length - 1])) {
          path.push(cameFrom.get(path[path.length - 1]))
        }

        return path.reverse()
      }

      const x = here % size
      const y = (here - x) / size

      for (const [dx, dy] of STEPS) {
        const next = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)
        const ground = next === to ? 1 : COST.get(grid[next])

        if (ground === undefined) {
          continue
        }

        const total = (best.get(here) ?? 0)
          + ground * Math.hypot(dx, dy) * (grid[next] === TILE.ROAD ? 1 : rough[next])

        if (total < (best.get(next) ?? Infinity)) {
          const bucket = Math.round(total * 4)

          best.set(next, total)
          cameFrom.set(next, here)
          buckets[bucket] ??= []
          buckets[bucket].push(next)
        }
      }
    }
  }

  return null
}

/**
 * Lays roads between settlements. Each town, village, keep and the citadel is joined to
 * its two nearest neighbours, where a route over land and bridges exists. Roads prefer
 * open ground, skirt forest and fen, never climb the downs, wander with the lie of the
 * land instead of running dead straight, and follow one another once they meet, so they
 * merge into a network instead of running side by side. Where a road has to cross a
 * river it does so on a bridge.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {import('./sites.mjs').Place[]} places - Named places on the map.
 * @param {number} seed - Generator seed.
 * @returns {number} How many road tiles were laid.
 */
export function layRoads(grid, size, places, seed) {
  const linked = places.filter((place) => LINKED.has(place.kind))
  const joined = new Set()
  const rough = new Float32Array(size * size)
  let laid = 0

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const bumps = fbm(x / size, y / size, Math.round(size / 14), 3, seed + 8100)

      rough[y * size + x] = 1.3 + 1.1 * bumps
    }
  }

  for (const place of linked) {
    const near = linked
      .filter((other) => other !== place)
      .map((other) => ({
        other,
        distance: Math.hypot(
          nearestWrappedDelta(other.x, place.x, size),
          nearestWrappedDelta(other.y, place.y, size),
        ),
      }))
      .filter((entry) => entry.distance <= REACH)
      .sort((a, b) => a.distance - b.distance)
      .slice(0, 2)

    for (const { other } of near) {
      const pair = [place.n, other.n].sort((a, b) => a - b).join('-')

      if (joined.has(pair)) {
        continue
      }

      joined.add(pair)

      const path = route(
        grid,
        size,
        rough,
        place.y * size + place.x,
        other.y * size + other.x,
      )

      for (let step = 1; path && step < path.length - 1; step++) {
        const tile = path[step]
        const before = path[step - 1]
        const corner = Math.floor(tile / size) * size + before % size
        const cut = tile % size !== before % size
          && Math.floor(tile / size) !== Math.floor(before / size)

        for (const paved of cut ? [tile, corner] : [tile]) {
          if (grid[paved] === TILE.RIVER) {
            grid[paved] = TILE.BRIDGE
          }
          else if (COST.has(grid[paved]) && grid[paved] !== TILE.BRIDGE
            && grid[paved] !== TILE.ROAD) {
            grid[paved] = TILE.ROAD
            laid++
          }
        }
      }
    }
  }

  return laid
}
