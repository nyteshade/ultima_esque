// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { reliefField } from '../relief/relief.mjs'
import { distanceTo } from './distance-to.mjs'
import { groundCycles } from './map-scale.mjs'
import { TILE, isWater } from './tiles.mjs'

/**
 * How many rivers rise for every square kilometre of land: 0.7. A temperate lowland is
 * drained by one to two kilometres of stream to the square kilometre; rivers of a
 * kilometre or two that join one another give about that.
 */
const RIVERS_PER_KM2 = 2

/** Square meters in a square kilometre. */
const M2_PER_KM2 = 1e6

/**
 * How far apart two springs rise at the least, in meters: 400, so two rivers do not rise
 * side by side and run down together.
 */
const SPRINGS_APART_METERS = 400

/**
 * Ground a river rises on: the hills, and the plain of wet country, where streams rise
 * from springs and bogs. How far the water must keep from a spring, in tiles: it rises
 * well inland.
 */
const SPRING_GROUND = new Set([
  TILE.DOWNS, TILE.MEADOW, TILE.WOODLAND, TILE.JUNGLE, TILE.TAIGA, TILE.HEATH,
])
const WATER_BEYOND = 6

/**
 * How much likelier a spring is under the crags, within the first figure's tiles of
 * them, than anywhere else: the high ground gathers the rain, and the longest rivers
 * rise there.
 */
const UNDER_CRAGS = Object.freeze({ within: 4, likelier: 4 })

/** How near the crags a river may run, in tiles: no nearer than the next tile but one. */
const CRAG_BANK = Math.SQRT2

/**
 * How much more a spring far from the sea is wanted than one near it: its chance goes as
 * its distance to the sea to this power, so the longest rivers are begun first and the
 * later ones join them.
 */
const FAR_FROM_SEA_WEIGHT = 2

/**
 * The most a river's course may cost, in steps over meadow: a river finds its sea or a
 * river to join long before this, which only ends the search for one that cannot.
 */
const MOST_COST = 2400

/**
 * The search's cost is kept in buckets this many to a step over meadow: fine enough that
 * two courses are told apart by a quarter of a step.
 */
const BUCKETS_PER_STEP = 4

/** Tries at a spring for each river wanted before the map makes do with fewer. */
const TRIES_EACH = 30

/**
 * How rough the ground is for a river, which bends it as land does: a factor from the
 * first figure less the second to the first plus it, from noise at its real size, its
 * broadest bends about 40 tiles apart and its least a few tiles, so a river meanders
 * across its plain instead of running straight.
 */
const ROUGH = Object.freeze({ mean: 1.4, spread: 1.2, cycles: 13, octaves: 5 })

/** The eight ways a river can flow from one tile to the next. */
const STEPS = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]

/**
 * How readily a river crosses each kind of ground. Ground not listed turns it aside: the
 * crags, which it does not cross. It runs down through the hills a little more dearly
 * than over the plain, so it leaves them by the shortest valley. A river is drawn at sea
 * level, and the precompute step lets the hills down to it: their relief rises from the
 * river's banks (`tools/relief/relief.mjs`), so its course through them is a valley and
 * it never climbs.
 */
export const RIVER_COST = new Map([
  [TILE.RIVER, 0.3],
  [TILE.DOWNS, 1.5],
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
 * What a river pays for each tile of height it would climb, in steps over meadow: a
 * hundred, so it takes any way down sooner than one up. Water does not climb; a river's
 * course through the hills goes down their valleys.
 */
const UPHILL = 100

/** What a step into open water costs: a river runs on into the sea it meets. */
const INTO_WATER = 0.5

/**
 * Finds a river's course from its spring to the nearest water by the cheapest way over
 * the ground it can cross, by Dijkstra's search with a bucket queue: the sea, a lake, or
 * another river to join.
 *
 * A tile is queued again whenever a cheaper way to it is found, so an entry in a dearer
 * bucket than the tile's best is stale and is passed over. The buckets are compared, not
 * the costs: a cost rounded up into its bucket is the tile's best all the same.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @param {Float32Array} rough - How much harder than usual each tile is to cross.
 * @param {number} from - Index of the spring's tile.
 * @param {number} [mostCost] - The dearest course looked for.
 * @param {Uint8Array} [kept] - 1 for a tile the river keeps off, whatever its ground.
 * @param {Float32Array} [relief] - The upland's height, in tiles (`tools/relief`): a
 *   river pays dearly for every tile of height it would climb, so it runs down out of
 *   the hills and never over a ridge.
 * @returns {number[] | null} Tile indices from the spring to the first tile of water
 *   or river, or `null` when there is none within reach.
 */
export function findCourse(
  grid, size, rough, from, mostCost = MOST_COST, kept = undefined, relief = undefined,
) {
  const best = new Map([[from, 0]])
  const cameFrom = new Map()
  /** @type {number[][]} */
  const buckets = [[from]]
  const bucketOf = (/** @type {number} */ cost) => Math.round(cost * BUCKETS_PER_STEP)

  for (let bucket = 0; bucket < buckets.length && bucket <= bucketOf(mostCost); bucket++) {
    for (const here of buckets[bucket] ?? []) {
      if (bucketOf(best.get(here) ?? Infinity) < bucket) {
        continue
      }

      if (here !== from && (isWater(grid[here]) || grid[here] === TILE.RIVER)) {
        const course = [here]

        while (cameFrom.has(course[course.length - 1])) {
          course.push(cameFrom.get(course[course.length - 1]))
        }

        return course.reverse()
      }

      const x = here % size
      const y = (here - x) / size

      for (const [dx, dy] of STEPS) {
        const next = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)
        const ground = isWater(grid[next]) ? INTO_WATER : RIVER_COST.get(grid[next])

        if (ground === undefined || kept?.[next] === 1) {
          continue
        }

        const total = (best.get(here) ?? 0) + ground * Math.hypot(dx, dy) * rough[next]
          + (relief ? UPHILL * Math.max(0, relief[next] - relief[here]) : 0)

        if (total < (best.get(next) ?? Infinity)) {
          best.set(next, total)
          cameFrom.set(next, here)
          ;(buckets[bucketOf(total)] ??= []).push(next)
        }
      }
    }
  }

  return null
}

/**
 * Measures how far every tile is from water, in steps of four directions over the
 * wrapping map.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @returns {Uint16Array} Steps to the nearest water tile; 0 on water.
 */
function stepsToWater(grid, size) {
  const steps = new Uint16Array(size * size).fill(65535)
  let frontier = []

  for (let i = 0; i < grid.length; i++) {
    if (isWater(grid[i])) {
      steps[i] = 0
      frontier.push(i)
    }
  }

  while (frontier.length > 0) {
    const next = []

    for (const i of frontier) {
      const x = i % size
      const y = (i - x) / size

      for (const j of [y * size + wrapIndex(x - 1, size), y * size + wrapIndex(x + 1, size),
        wrapIndex(y - 1, size) * size + x, wrapIndex(y + 1, size) * size + x]) {
        if (steps[j] > steps[i] + 1) {
          steps[j] = steps[i] + 1
          next.push(j)
        }
      }
    }

    frontier = next
  }

  return steps
}

/**
 * Carves rivers into a painted map.
 *
 * Each river rises well inland, most often in the hills under the crags, and finds its
 * way down to the nearest sea or lake, or the river it joins. Springs far from the sea
 * are begun first, so the longest rivers are laid first and the later ones join them as
 * tributaries instead of running beside them. A river never climbs: the crags turn it
 * aside, and the precompute step lets the hills down to it where it runs through them.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @param {number} tileMeters - Side of a tile, in meters.
 * @returns {number} How many river tiles were carved.
 */
export function carveRivers(grid, size, seed, tileMeters) {
  const rng = mulberry32(seed + 8800)
  const rough = new Float32Array(size * size)
  const toWater = stepsToWater(grid, size)
  const toCrags = distanceTo((i) => grid[i] === TILE.CRAGS || grid[i] === TILE.EMBERFIELD,
    size, UNDER_CRAGS.within)
  // A river keeps a tile off the crags: it is drawn at sea level, and a crag's cliff
  // standing straight out of it would be no river bank.
  const kept = Uint8Array.from(toCrags, (distance) => (distance <= CRAG_BANK ? 1 : 0))
  const relief = reliefField(
    (i) => grid[i] === TILE.DOWNS || grid[i] === TILE.CRAGS || grid[i] === TILE.EMBERFIELD,
    () => false,
    size,
  )
  const roughCycles = groundCycles(ROUGH.cycles, size)
  /** @type {{ x: number, y: number, key: number }[]} */
  const springs = []
  let land = 0
  let carved = 0

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const i = y * size + x

      rough[i] = ROUGH.mean
        + ROUGH.spread * fbm(x / size, y / size, roughCycles, ROUGH.octaves, seed + 8900)
      land += isWater(grid[i]) ? 0 : 1

      if (toWater[i] > WATER_BEYOND && SPRING_GROUND.has(grid[i]) && kept[i] === 0) {
        const weight = toWater[i] ** FAR_FROM_SEA_WEIGHT
          * (toCrags[i] <= UNDER_CRAGS.within ? UNDER_CRAGS.likelier : 1)

        // Weighted choice without replacement: the larger key goes first.
        springs.push({ x, y, key: rng() ** (1 / weight) })
      }
    }
  }

  springs.sort((a, b) => b.key - a.key)

  const wanted = Math.round(RIVERS_PER_KM2 * land * tileMeters * tileMeters / M2_PER_KM2)
  const apart = SPRINGS_APART_METERS / tileMeters
  /** @type {{ x: number, y: number }[]} */
  const begun = []

  for (let tried = 0; tried < springs.length && tried < wanted * TRIES_EACH
    && begun.length < wanted; tried++) {
    const spring = springs[tried]
    const far = begun.every((other) => Math.hypot(
      nearestWrappedDelta(spring.x, other.x, size),
      nearestWrappedDelta(spring.y, other.y, size),
    ) > apart)
    const from = spring.y * size + spring.x

    if (!far || grid[from] === TILE.RIVER) {
      continue
    }

    const course = findCourse(grid, size, rough, from, MOST_COST, kept, relief)

    if (!course) {
      continue
    }

    begun.push(spring)

    // Every tile but the last, which is the water or river it runs into. A diagonal step
    // takes the corner too, so the river is joined edge to edge.
    for (let step = 0; step < course.length - 1; step++) {
      const tile = course[step]
      const before = course[Math.max(0, step - 1)]
      const corner = Math.floor(tile / size) * size + before % size
      const cut = tile % size !== before % size
        && Math.floor(tile / size) !== Math.floor(before / size)

      for (const wet of cut ? [corner, tile] : [tile]) {
        if (RIVER_COST.has(grid[wet]) && grid[wet] !== TILE.RIVER) {
          grid[wet] = TILE.RIVER
          carved++
        }
      }
    }
  }

  return carved
}
