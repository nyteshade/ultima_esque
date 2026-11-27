// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { wrapIndex } from '../shared/wrap.mjs'
import { reliefField } from '../tools/relief/relief.mjs'
import { MERIDIAN_SEED } from '../tools/worldgen/generate.mjs'
import { landmasses, theSea } from '../tools/worldgen/landmasses.mjs'
import { NECK_REACH_TILES, PASS_NECK_TILES } from '../tools/worldgen/passes.mjs'
import { paintTerrain } from '../tools/worldgen/terrain.mjs'
import { TILE, isWater } from '../tools/worldgen/tiles.mjs'
import {
  AROUND, TILE_METERS, at, grid, settlements, size,
} from './support/generated-map.mjs'

/**
 * A continent is a landmass at least this far across, in meters: the owner's "two or
 * three continents of 5 to 8 km". There are two or three, none wider than the second
 * figure, and together they hold at least this share of the land; the rest is islands.
 */
const CONTINENT_ACROSS = Object.freeze({ least: 5000, most: 8000 })
const CONTINENTS_COUNT = Object.freeze({ least: 2, most: 3 })
const CONTINENTS_HOLD = 0.8

/**
 * How finely the span of a landmass is looked for: across it in this many directions,
 * evenly over half a turn.
 */
const SPAN_DIRECTIONS = 32

/**
 * A pass's col, the highest a road over it climbs, stands at least the first figure
 * above the plain (it climbs over the hills, it is not a gap through them) and at most
 * the second, low enough for a road: two thirds of the crests of the world's ranges,
 * which stand at about 300 m (`RELIEF_PEAK_TILES`). The range rises at least the third
 * figure above its col on both sides.
 */
const COL_METERS = Object.freeze({ least: 30, most: 200, crestsAbove: 80 })

/**
 * A road crosses a pass when it runs from at least this far out on one side of the col,
 * across the crest, to as far out on the other side, in tiles: past the neck's foot.
 */
const CROSSED_FROM_TILES = PASS_NECK_TILES + 5

/** The longest river runs at least this far, in meters: several kilometres. */
const LONGEST_RIVER_LEAST = 3000

/**
 * How much the land a river runs through may rise on its way down to the sea, in tiles
 * of height: two, 20 m, the height of a bank where the river runs past the foot of a
 * hill. A river that cut through a ridge would climb its whole height, 50 m and more.
 */
const RIVER_RISES_AT_MOST = 2

/** At least this share of the settlements stand on the continents. */
const SETTLED_ON_CONTINENTS = 0.8

const { label, sizes } = landmasses(grid, size)
const { ranges } = paintTerrain(size, MERIDIAN_SEED)
const HILLS = new Set([TILE.DOWNS, TILE.CRAGS, TILE.EMBERFIELD])
const roadLike = (/** @type {number} */ tile) => tile === TILE.ROAD || tile === TILE.BRIDGE
const channel = (/** @type {number} */ tile) => tile === TILE.RIVER || tile === TILE.BRIDGE
/** The relief of the land as the precompute step raises it: roads take the ground's height. */
const relief = reliefField((i) => HILLS.has(grid[i]), (i) => grid[i] === TILE.ROAD, size)

/**
 * @param {number} id - A landmass.
 * @returns {number} How far across it is at its widest, in meters, unwrapped over the
 *   seams.
 */
function spanOf(id) {
  const start = label.indexOf(id)
  const ux = new Float64Array(size * size).fill(NaN)
  const uy = new Float64Array(size * size).fill(NaN)
  const queue = [start]

  ux[start] = start % size
  uy[start] = Math.floor(start / size)

  for (let next = 0; next < queue.length; next++) {
    const here = queue[next]
    const x = here % size
    const y = (here - x) / size

    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const there = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)

      if (label[there] === id && Number.isNaN(ux[there])) {
        ux[there] = ux[here] + dx
        uy[there] = uy[here] + dy
        queue.push(there)
      }
    }
  }

  let widest = 0

  for (let way = 0; way < SPAN_DIRECTIONS; way++) {
    const cos = Math.cos(way * Math.PI / SPAN_DIRECTIONS)
    const sin = Math.sin(way * Math.PI / SPAN_DIRECTIONS)
    let low = Infinity
    let high = -Infinity

    for (const tile of queue) {
      low = Math.min(low, ux[tile] * cos + uy[tile] * sin)
      high = Math.max(high, ux[tile] * cos + uy[tile] * sin)
    }

    widest = Math.max(widest, high - low + 1)
  }

  return widest * TILE_METERS
}

/**
 * Square meters a landmass must cover before its span is measured: a square kilometre,
 * far less than any landmass 5 km across, so only the islets are passed over.
 */
const MEASURED_FROM_M2 = 1e6

const continents = sizes.map((_, id) => id)
  .filter((id) => sizes[id] * TILE_METERS ** 2 >= MEASURED_FROM_M2)
  .filter((id) => spanOf(id) >= CONTINENT_ACROSS.least)

test('the land is two or three continents of five to eight kilometres, with islands', () => {
  const land = grid.filter((tile) => !isWater(tile)).length
  const held = continents.reduce((sum, id) => sum + sizes[id], 0) / land

  assert.ok(continents.length >= CONTINENTS_COUNT.least, `${continents.length} continents`)
  assert.ok(continents.length <= CONTINENTS_COUNT.most, `${continents.length} continents`)

  for (const id of continents) {
    assert.ok(spanOf(id) <= CONTINENT_ACROSS.most, `a continent ${spanOf(id)} m across`)
  }

  assert.ok(held >= CONTINENTS_HOLD, `the continents hold ${held.toFixed(2)} of the land`)
  assert.ok(sizes.length > continents.length, 'there are no islands')
})

test('the polar caps keep land under the ice at the pole', () => {
  // The pole is the map's top and bottom rows, which meet at the seam.
  const polar = []

  for (const y of [0, size - 1]) {
    for (let x = 0; x < size; x++) {
      if (at(x, y) === TILE.SNOWFIELD) {
        polar.push(x)
      }
    }
  }

  assert.ok(polar.length > 0, 'no snowfield stands on the pole')
})

/**
 * Measures the land round a pass.
 *
 * @param {import('../tools/worldgen/passes.mjs').Pass} pass - The pass.
 * @returns {{ col: number, crests: number[], crossed: boolean }} The highest its way
 *   over climbs, in meters; the highest the range stands either side of it, in meters;
 *   and whether a road runs over it from one side to the other.
 */
function aroundPass(pass) {
  const col = { x: Math.round(pass.x), y: Math.round(pass.y) }
  /** A tile near the col: its index, how far across the crest and along it it lies. */
  const near = []

  for (let dy = -NECK_REACH_TILES; dy <= NECK_REACH_TILES; dy++) {
    for (let dx = -NECK_REACH_TILES; dx <= NECK_REACH_TILES; dx++) {
      if (Math.hypot(dx, dy) <= NECK_REACH_TILES) {
        near.push({
          i: wrapIndex(col.y + dy, size) * size + wrapIndex(col.x + dx, size),
          across: dx * pass.across.x + dy * pass.across.y,
          along: dy * pass.across.x - dx * pass.across.y,
        })
      }
    }
  }

  const height = (/** @type {typeof near} */ tiles) =>
    Math.max(0, ...tiles.map((tile) => relief[tile.i])) * TILE_METERS
  const overCol = near.filter((tile) => Math.abs(tile.along) < 1
    && Math.abs(tile.across) <= PASS_NECK_TILES)
  const crests = [-1, 1].map((side) => height(near.filter((tile) =>
    tile.along * side >= PASS_NECK_TILES)))
  // The roads near the col that reach the neck, followed out from it.
  const roads = new Set(near.filter((tile) => roadLike(grid[tile.i])).map((tile) => tile.i))
  const reached = new Set(overCol.filter((tile) => roads.has(tile.i)).map((tile) => tile.i))
  const queue = [...reached]

  for (let next = 0; next < queue.length; next++) {
    const x = queue[next] % size
    const y = (queue[next] - x) / size

    for (const [dx, dy] of AROUND) {
      const there = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)

      if (roads.has(there) && !reached.has(there)) {
        reached.add(there)
        queue.push(there)
      }
    }
  }

  const sides = near.filter((tile) => reached.has(tile.i)).map((tile) => tile.across)

  return {
    col: height(overCol),
    crests,
    crossed: sides.some((across) => across <= -CROSSED_FROM_TILES)
      && sides.some((across) => across >= CROSSED_FROM_TILES),
  }
}

test('every range has a pass low enough for a road, with the range higher on both sides', () => {
  const crossedRanges = ranges.filter((range) => range.crossed)

  assert.ok(crossedRanges.length >= continents.length, 'a continent has no range')

  for (const [which, range] of crossedRanges.entries()) {
    assert.ok(range.passes.length > 0, `range ${which} has no pass`)

    for (const pass of range.passes) {
      const { col, crests } = aroundPass(pass)
      const where = `the pass at (${Math.round(pass.x)}, ${Math.round(pass.y)})`

      assert.ok(col >= COL_METERS.least, `${where} climbs only ${col.toFixed(0)} m`)
      assert.ok(col <= COL_METERS.most, `${where} climbs ${col.toFixed(0)} m`)

      for (const crest of crests) {
        assert.ok(crest >= col + COL_METERS.crestsAbove,
          `${where}: the range stands only ${crest.toFixed(0)} m beside a ${col.toFixed(0)} m col`)
      }
    }
  }
})

test('a road crosses a range by a pass', () => {
  const crossed = ranges.flatMap((range) => range.passes).filter((pass) => aroundPass(pass).crossed)

  assert.ok(crossed.length >= 1, 'no road crosses any pass')
})

test('rivers run several kilometres, and never climb on their way down to the sea', () => {
  // The land a river runs through, its own channel not counted: the relief with the
  // river taking the ground's height round it, as a road does.
  const banks = reliefField((i) => HILLS.has(grid[i]),
    (i) => grid[i] === TILE.ROAD || channel(grid[i]), size)
  // Rivers are walked up from their mouths on the sea, on through any lake they pass
  // through: a river that runs into a lake and out of it again is one river.
  const sea = theSea(grid, size)
  const lake = (/** @type {number} */ i) => isWater(grid[i]) && sea[i] === 0
  const below = new Int32Array(size * size).fill(-2)
  const fromMouth = new Float64Array(size * size)
  const highestBelow = new Float32Array(size * size)
  const queue = []

  for (let i = 0; i < grid.length; i++) {
    const x = i % size
    const y = (i - x) / size

    if (grid[i] === TILE.RIVER && AROUND.some(([dx, dy]) =>
      sea[wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)] === 1)) {
      below[i] = -1
      fromMouth[i] = TILE_METERS
      highestBelow[i] = banks[i]
      queue.push(i)
    }
  }

  for (let next = 0; next < queue.length; next++) {
    const here = queue[next]
    const x = here % size
    const y = (here - x) / size

    for (const [dx, dy] of AROUND) {
      const there = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)

      if ((channel(grid[there]) || lake(there)) && below[there] === -2) {
        below[there] = here
        fromMouth[there] = fromMouth[here] + Math.hypot(dx, dy) * TILE_METERS
        highestBelow[there] = Math.max(banks[there], highestBelow[here])
        assert.ok(highestBelow[here] - banks[there] <= RIVER_RISES_AT_MOST,
          `the river at (${there % size}, ${Math.floor(there / size)}) climbs `
          + `${((highestBelow[here] - banks[there]) * TILE_METERS).toFixed(0)} m on its way down`)
        queue.push(there)
      }
    }
  }

  const longest = Math.max(...queue.map((tile) => fromMouth[tile]))

  assert.ok(longest >= LONGEST_RIVER_LEAST, `the longest river runs ${longest.toFixed(0)} m`)
})

test('most settlements stand on the continents, and each landmass\'s are joined by roads', () => {
  const onContinents = settlements.filter((place) =>
    continents.includes(label[place.y * size + place.x]))
  // Every road and bridge joined to every other it touches, and each settlement to the
  // road at its gate, which `worldgen-places.test.mjs` holds to be there.
  const network = new Int32Array(size * size).fill(-1)
  let networks = 0

  for (let start = 0; start < grid.length; start++) {
    if (roadLike(grid[start]) && network[start] < 0) {
      const queue = [start]

      network[start] = networks

      for (let next = 0; next < queue.length; next++) {
        const x = queue[next] % size
        const y = (queue[next] - x) / size

        for (const [dx, dy] of AROUND) {
          const there = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)

          if (roadLike(grid[there]) && network[there] < 0) {
            network[there] = networks
            queue.push(there)
          }
        }
      }

      networks++
    }
  }

  /** The networks of the roads next to a settlement's footprint, by its landmass. */
  const joined = new Map()

  for (const place of settlements) {
    const half = Math.ceil(Math.max(/** @type {any} */ (place.footprint).widthMeters,
      /** @type {any} */ (place.footprint).depthMeters) / 2 / TILE_METERS) + 1
    const touching = new Set()

    for (let dy = -half; dy <= half; dy++) {
      for (let dx = -half; dx <= half; dx++) {
        const i = wrapIndex(place.y + dy, size) * size + wrapIndex(place.x + dx, size)

        if (network[i] >= 0) {
          touching.add(network[i])
        }
      }
    }

    const land = label[place.y * size + place.x]

    joined.set(land, [...(joined.get(land) ?? []), { name: place.name, touching }])
  }

  assert.ok(onContinents.length >= SETTLED_ON_CONTINENTS * settlements.length,
    `only ${onContinents.length} of ${settlements.length} settlements stand on the continents`)

  for (const list of joined.values()) {
    const shared = [...list[0].touching].filter((road) =>
      list.every((/** @type {any} */ place) => place.touching.has(road)))

    assert.ok(shared.length > 0,
      `${list.map((/** @type {any} */ place) => place.name).join(', ')} are not joined by one road`)
  }
})
