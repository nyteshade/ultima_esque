// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { reliefField } from '../relief/relief.mjs'
import { landmasses } from './landmasses.mjs'
import { groundCycles } from './map-scale.mjs'
import { TILE, isWater } from './tiles.mjs'

/** Kinds of place that roads run between. */
const LINKED = new Set(['town', 'village', 'castle', 'citadel'])

/**
 * Farthest apart two settlements can be and still be joined by a road of their own, in
 * meters: 4 km, an hour's walk. Two farther apart are joined through the ones between.
 */
const REACH_METERS = 4000

/** How many of its nearest neighbours each settlement is joined to, where it can be. */
const NEIGHBOURS = 2

/**
 * The dearest route looked for, as a share of the straight way's length over meadow:
 * four times, for a road that must go round a lake or over a pass.
 */
const MOST_DETOUR = 4

/** The search's cost is kept in buckets this many to a step over meadow. */
const BUCKETS_PER_STEP = 4

/** The eight moves a road can make from one tile to the next. */
const STEPS = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]

/**
 * How hard each kind of ground is to build a road across, against a step over meadow.
 * Ground not listed can't be: water, and the crags. A road over the hills is dear, and
 * dearer for every meter it climbs or falls (`CLIMB`), so it keeps to the valleys and
 * crosses a range at its lowest pass.
 */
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
  [TILE.DOWNS, 2.5],
  [TILE.JUNGLE, 3.5],
  [TILE.FEN, 4],
  [TILE.RIVER, 7],
])

/**
 * What a road pays for each tile of height it climbs or falls, in steps over meadow:
 * ten. A tile's height is ten of its widths' worth of road on the flat, so a road takes
 * a way ten times as long sooner than one that climbs at 1 in 1; at 1 in 10, about the
 * steepest a laden cart takes, the climb doubles a step's cost.
 */
const CLIMB = 10

/**
 * How much rougher than meadow the ground is: a factor from the first figure less the
 * second to the first plus it, from noise at its real size about 14 tiles from bump to
 * bump, which bends roads with the lie of the land.
 */
const ROUGH = Object.freeze({ mean: 1.3, spread: 1.1, cycles: 37, octaves: 3 })

/**
 * @typedef {object} RoadGround
 * @property {Uint8Array} grid - Row-major tile numbers.
 * @property {number} size - Map width and height, in tiles.
 * @property {Float32Array} rough - How much harder than usual each tile is to cross.
 * @property {Float32Array} relief - The upland's height, in tiles.
 * @property {Uint8Array} built - 1 for every tile under a site's footprint.
 * @property {Float64Array} best - Scratch: cheapest cost found to each tile.
 * @property {Int32Array} cameFrom - Scratch: the tile each was reached from.
 */

/**
 * Finds the cheapest route from a tile to the first tile that is a goal, over ground a
 * road can cross, by Dijkstra's search with a bucket queue.
 *
 * @param {RoadGround} ground - The map and the search's scratch.
 * @param {number} from - Index of the starting tile.
 * @param {(i: number) => boolean} goal - True for a tile the road may end at.
 * @param {number} mostCost - The dearest route looked for.
 * @returns {number[] | null} Tile indices from start to goal, or `null` if there is none.
 */
function route(ground, from, goal, mostCost) {
  const { grid, size, rough, relief, built, best, cameFrom } = ground
  /** @type {number[]} */
  const touched = [from]
  /** @type {number[][]} */
  const buckets = [[from]]
  const bucketOf = (/** @type {number} */ cost) => Math.round(cost * BUCKETS_PER_STEP)
  let found = -1

  best[from] = 0

  for (let bucket = 0; bucket < buckets.length && bucket <= bucketOf(mostCost) && found < 0;
    bucket++) {
    for (const here of buckets[bucket] ?? []) {
      // A tile is queued again each time a cheaper way to it is found, so an entry in a
      // dearer bucket than the tile's best is stale. The buckets are compared, not the
      // costs: a cost that was rounded up into its bucket is not stale.
      if (bucketOf(best[here]) < bucket) {
        continue
      }

      if (here !== from && goal(here)) {
        found = here
        break
      }

      const x = here % size
      const y = (here - x) / size

      for (const [dx, dy] of STEPS) {
        const next = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)
        const cost = goal(next) ? 1 : COST.get(grid[next])

        if (cost === undefined || built[next] === 1) {
          continue
        }

        const total = best[here]
          + cost * Math.hypot(dx, dy) * (grid[next] === TILE.ROAD ? 1 : rough[next])
          + CLIMB * Math.abs(relief[next] - relief[here])

        if (total < best[next]) {
          if (best[next] === Infinity) {
            touched.push(next)
          }

          best[next] = total
          cameFrom[next] = here
          ;(buckets[bucketOf(total)] ??= []).push(next)
        }
      }
    }
  }

  const path = found < 0 ? null : [found]

  while (path && path[path.length - 1] !== from) {
    path.push(cameFrom[path[path.length - 1]])
  }

  for (const tile of touched) {
    best[tile] = Infinity
  }

  return path ? path.reverse() : null
}

/**
 * Lays roads between settlements, gate to gate. Each town, village, keep and the citadel
 * is joined to its nearest neighbours on its own landmass, and every landmass's
 * settlements are joined into one network by its shortest links. A settlement alone on
 * its landmass has a road from its gate down to the shore, where a boat puts in. A road
 * begins and ends on the tile in front of a gate, so it leads to the gate whichever way
 * the gate looks, and goes round every site's footprint. Roads prefer open ground, skirt
 * forest and fen, cross the hills at their passes, wander with the lie of the land
 * instead of running dead straight, and follow one another once they meet, so they
 * merge into a network instead of running side by side. Where a road has to cross a
 * river it does so on a bridge.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {import('./siting.mjs').Site[]} sites - Every place's site.
 * @param {Uint8Array} built - 1 for every tile under a footprint.
 * @param {number} seed - Generator seed.
 * @param {number} tileMeters - Side of a tile, in meters.
 * @returns {number} How many road tiles were laid.
 */
export function layRoads(grid, size, sites, built, seed, tileMeters) {
  const linked = sites.filter((site) => LINKED.has(site.place.kind) && site.gateTile)
  const gate = (/** @type {import('./siting.mjs').Site} */ site) => {
    const [x, y] = /** @type {number[]} */ (site.gateTile)

    return y * size + x
  }
  const rough = new Float32Array(size * size)
  const roughCycles = groundCycles(ROUGH.cycles, size)
  const relief = reliefField(
    (i) => grid[i] === TILE.DOWNS || grid[i] === TILE.CRAGS || grid[i] === TILE.EMBERFIELD,
    (i) => grid[i] === TILE.ROAD,
    size,
  )
  const { label } = landmasses(grid, size)
  /** @type {RoadGround} */
  const ground = {
    grid, size, rough, relief, built,
    best: new Float64Array(size * size).fill(Infinity),
    cameFrom: new Int32Array(size * size),
  }
  const apart = (/** @type {import('./siting.mjs').Site} */ a,
    /** @type {import('./siting.mjs').Site} */ b) => Math.hypot(
    nearestWrappedDelta(a.place.x, b.place.x, size),
    nearestWrappedDelta(a.place.y, b.place.y, size),
  )
  const sameLand = (/** @type {import('./siting.mjs').Site} */ a,
    /** @type {import('./siting.mjs').Site} */ b) => label[gate(a)] === label[gate(b)]
  let laid = 0

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      rough[y * size + x] = ROUGH.mean
        + ROUGH.spread * fbm(x / size, y / size, roughCycles, ROUGH.octaves, seed + 8100)
    }
  }

  /** @param {number[]} path - Tiles from one end of a road to the other. */
  const pave = (path) => {
    // Both ends are paved too: they are the ground before the gates.
    for (let step = 0; step < path.length; step++) {
      const tile = path[step]
      const before = path[Math.max(0, step - 1)]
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

  // The links wanted: each settlement's nearest neighbours on its landmass, and the
  // shortest links that join every landmass's settlements into one (Kruskal's way).
  const pairs = linked.flatMap((a, i) => linked.slice(i + 1)
    .filter((b) => sameLand(a, b) && apart(a, b) * tileMeters <= REACH_METERS)
    .map((b) => ({ a, b, distance: apart(a, b) })))
    .sort((p, q) => p.distance - q.distance)
  const group = new Map(linked.map((site) => [site, site]))
  const root = (/** @type {import('./siting.mjs').Site} */ site) => {
    let at = site

    while (group.get(at) !== at) {
      at = /** @type {import('./siting.mjs').Site} */ (group.get(at))
    }

    return at
  }
  const nearest = new Set(linked.flatMap((site) => pairs
    .filter((pair) => pair.a === site || pair.b === site)
    .slice(0, NEIGHBOURS)))
  const wanted = pairs.filter((pair) => nearest.has(pair) || root(pair.a) !== root(pair.b)
    ? (group.set(root(pair.a), root(pair.b)), true)
    : false)

  for (const { a, b, distance } of wanted) {
    const to = gate(b)
    const path = route(ground, gate(a), (i) => i === to, distance * MOST_DETOUR)

    if (path) {
      pave(path)
    }
  }

  // A settlement left with no road at its gate (alone on its landmass, or walled off
  // from its neighbours by crags) is given one to the nearest shore.
  const shore = (/** @type {number} */ i) => {
    const x = i % size
    const y = (i - x) / size

    return !isWater(grid[i]) && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([dx, dy]) =>
      isWater(grid[wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)]))
  }

  for (const site of linked) {
    if (grid[gate(site)] !== TILE.ROAD) {
      const path = route(ground, gate(site), (i) => grid[i] === TILE.ROAD || shore(i),
        REACH_METERS / tileMeters * MOST_DETOUR)

      if (path) {
        pave(path)
      }
    }
  }

  return laid
}
