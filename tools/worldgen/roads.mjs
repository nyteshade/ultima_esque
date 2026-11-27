// @ts-check

import { fbm } from '../../shared/noise.mjs'
import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { reliefField } from '../relief/relief.mjs'
import { landmasses } from './landmasses.mjs'
import { PASS_NECK_TILES } from './passes.mjs'
import { groundCycles } from './map-scale.mjs'
import { TILE, isWater } from './tiles.mjs'

/** Kinds of place that roads run between. */
const LINKED = new Set(['town', 'village', 'castle', 'citadel'])

/**
 * Farthest apart two settlements can be and still be joined as neighbours by a road of
 * their own, in meters: 4 km, an hour's walk. Two farther apart are joined through the
 * ones between, or, where there are none between, by the shortest link that joins their
 * landmass's settlements into one.
 */
const REACH_METERS = 4000

/**
 * How far from a pass a settlement may stand and still be joined over it, in meters:
 * 3 km, under an hour's walk from the col. A pass is the way over its range, and the
 * nearest settlement on either side within reach is joined over it, as the old roads
 * crossed the hills by their passes.
 */
const OVER_A_PASS_METERS = 3000

/**
 * How near a pass, in tiles, each half of the road over it keeps to its own side of the
 * range: two and a half times the neck's half-width (`PASS_NECK_TILES`), out past the
 * foot of the hills either side, so the road climbs to the col from one side and goes
 * down the other, and does not come back down the way it went up to join a road round
 * the range's end.
 */
const OWN_SIDE_TILES = 2.5 * PASS_NECK_TILES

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
 * Ground not listed can't be: water, and the crags. The hills' ground is rough grass
 * and stone, a little harder than heath; what makes a road over the hills dear is how
 * far it climbs and falls, which `CLIMB` counts, and is not counted twice here. So a road
 * keeps to the valleys, and crosses a range at its lowest pass where the pass is shorter
 * than the way round. A river is crossed on a bridge, which costs as much to build and
 * keep as a quarter of a kilometre of road, so a road goes some way round sooner than
 * cross a river, and does not cross and cross again a river that winds beside it.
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
  [TILE.DOWNS, 1.3],
  [TILE.JUNGLE, 3.5],
  [TILE.FEN, 4],
  [TILE.RIVER, 25],
])

/**
 * What a road pays for each tile of height it climbs or falls, in steps over meadow:
 * five and a half, as long as a road on the flat five and a half times the height. By
 * Naismith's rule a walker takes as long over a meter of climb as over 8.3 m of flat
 * (an hour to 600 m of climb against an hour to 5 km), and by Langmuir's on a steep
 * descent as long again over a meter of fall as over 2.8 m of flat (ten minutes to
 * 300 m). A road is travelled both ways, so each meter it rises or falls costs about
 * (8.3 + 2.8) / 2 of flat road. At 1 in 10, about the steepest a laden cart takes, the
 * climb adds half again to a step's cost.
 */
const CLIMB = 5.5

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
 * @param {(i: number) => boolean} [keptOff] - True for a tile this road may not cross.
 * @param {(i: number, cost: number) => void} [reached] - Told the cheapest cost to each
 *   tile the search reaches, as it is settled.
 * @returns {number[] | null} Tile indices from start to goal, or `null` if there is none.
 */
function route(ground, from, goal, mostCost, keptOff = () => false, reached = () => {}) {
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

      reached(here, best[here])

      if (here !== from && goal(here)) {
        found = here
        break
      }

      const x = here % size
      const y = (here - x) / size

      for (const [dx, dy] of STEPS) {
        const next = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)
        const cost = goal(next) ? 1 : COST.get(grid[next])

        if (cost === undefined || built[next] === 1 || keptOff(next)) {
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
 * merge into a network instead of running side by side. Every pass with settlements on
 * both sides of its range within reach carries a road over it, between the nearest on
 * each side. Where a road has to cross a river it does so on a bridge.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {import('./siting.mjs').Site[]} sites - Every place's site.
 * @param {Uint8Array} built - 1 for every tile under a footprint.
 * @param {number} seed - Generator seed.
 * @param {number} tileMeters - Side of a tile, in meters.
 * @param {{ x: number, y: number, across: { x: number, y: number } }[]} passes - Each
 *   pass's middle, in tiles, and the way over it (`ranges.mjs`).
 * @returns {number} How many road tiles were laid.
 */
export function layRoads(grid, size, sites, built, seed, tileMeters, passes) {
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

  // The links wanted: each settlement's nearest neighbours on its landmass within reach,
  // and the shortest links, however long, that join every landmass's settlements into
  // one (Kruskal's way).
  const pairs = linked.flatMap((a, i) => linked.slice(i + 1)
    .filter((b) => sameLand(a, b))
    .map((b) => ({ a, b, distance: apart(a, b) })))
    .sort((p, q) => p.distance - q.distance)
  const inReach = pairs.filter((pair) => pair.distance * tileMeters <= REACH_METERS)
  const group = new Map(linked.map((site) => [site, site]))
  const root = (/** @type {import('./siting.mjs').Site} */ site) => {
    let at = site

    while (group.get(at) !== at) {
      at = /** @type {import('./siting.mjs').Site} */ (group.get(at))
    }

    return at
  }
  const nearest = new Set(linked.flatMap((site) => inReach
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

  for (const pass of passes) {
    const col = wrapIndex(Math.round(pass.y), size) * size + wrapIndex(Math.round(pass.x), size)
    /** A tile's offset from the col: across the crest, and its distance. */
    const fromCol = (/** @type {number} */ i) => {
      const x = nearestWrappedDelta(i % size, col % size, size)
      const y = nearestWrappedDelta(Math.floor(i / size), Math.floor(col / size), size)

      return { across: x * pass.across.x + y * pass.across.y, apart: Math.hypot(x, y) }
    }
    const nearestOn = (/** @type {number} */ side) => linked
      .filter((site) => label[gate(site)] === label[col]
        && fromCol(gate(site)).apart * tileMeters <= OVER_A_PASS_METERS
        && Math.sign(fromCol(gate(site)).across) === side)
      .sort((a, b) => fromCol(gate(a)).apart - fromCol(gate(b)).apart)[0]
    const near = nearestOn(-1)
    const beyond = nearestOn(1)
    // Which side of the range a tile near the col lies on: -1, 1, or 0 farther off than
    // `OWN_SIDE_TILES`, where either side may be crossed.
    const sideOf = (/** @type {number} */ i) =>
      (fromCol(i).apart > OWN_SIDE_TILES ? 0 : Math.sign(fromCol(i).across))
    // The road crosses the crest at the tile of the neck that makes the whole way
    // cheapest: the cost from each side to every tile on the crest line in the neck is
    // found, and the two halves are laid to the cheapest.
    const onCrest = (/** @type {number} */ i) => Math.abs(fromCol(i).across) < 1
      && fromCol(i).apart <= PASS_NECK_TILES && COST.has(grid[i])
    const costsFrom = (/** @type {number} */ start, /** @type {number} */ side) => {
      /** @type {Map<number, number>} */
      const costs = new Map()

      route(ground, start, () => false, fromCol(start).apart * MOST_DETOUR,
        (i) => sideOf(i) === -side, (i, cost) => {
          if (onCrest(i)) {
            costs.set(i, cost)
          }
        })

      return costs
    }

    if (near && beyond) {
      const fromNear = costsFrom(gate(near), -1)
      const fromBeyond = costsFrom(gate(beyond), 1)
      const top = [...fromNear.keys()].filter((i) => fromBeyond.has(i)).sort((a, b) =>
        /** @type {number} */ (fromNear.get(a)) + /** @type {number} */ (fromBeyond.get(a))
        - /** @type {number} */ (fromNear.get(b)) - /** @type {number} */ (fromBeyond.get(b))
        || a - b)[0]

      if (top !== undefined) {
        for (const [start, side] of [[gate(near), -1], [gate(beyond), 1]]) {
          const half = route(ground, start, (i) => i === top, fromCol(start).apart * MOST_DETOUR,
            (i) => sideOf(i) === -side)

          if (half) {
            pave(half)
          }
        }
      }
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
