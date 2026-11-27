// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { nearestWrappedDelta } from '../shared/wrap.mjs'
import { generateWorldMap, readConfig } from '../tools/worldgen/generate.mjs'
import {
  FIELD_LEAST, FIELD_SIZES, FIELD_SPREAD, NEAREST_FIELD,
} from '../tools/worldgen/farms.mjs'
import { TILE, isWater } from '../tools/worldgen/tiles.mjs'
import {
  AROUND, SETTLED, TILE_METERS, at, find, grid, halves, map, settlements, size,
} from './support/generated-map.mjs'

/** The least length of the longest river, in meters: a river runs kilometres. */
const LONGEST_RIVER_LEAST = 1000

test('the map is the same every time it is generated, at the size the world config sets', () => {
  assert.equal(size, readConfig().mapTiles)
  assert.equal(map.height, size)
  assert.deepEqual(generateWorldMap(), map)
})

test('about three tenths of the map is land', () => {
  const land = grid.filter((tile) => !isWater(tile)).length / grid.length

  assert.ok(land > 0.27 && land < 0.34, `land share is ${land.toFixed(3)}`)
})

test('every road tile touches more road, a bridge or a settlement', () => {
  const roads = find(TILE.ROAD)

  assert.ok(roads.length > 300, `only ${roads.length} road tiles`)

  for (const [x, y] of roads) {
    const joined = AROUND.some(([dx, dy]) => {
      const tile = at(x + dx, y + dy)

      return tile === TILE.ROAD || tile === TILE.BRIDGE || SETTLED.has(tile)
    })

    assert.ok(joined, `road tile at (${x}, ${y}) leads nowhere`)
  }
})

test('every river tile touches more river, a bridge or open water', () => {
  const rivers = find(TILE.RIVER)

  assert.ok(rivers.length > 300, `only ${rivers.length} river tiles`)

  for (const [x, y] of rivers) {
    const flows = AROUND.some(([dx, dy]) => {
      const tile = at(x + dx, y + dy)

      return tile === TILE.RIVER || tile === TILE.BRIDGE || isWater(tile)
    })

    assert.ok(flows, `river tile at (${x}, ${y}) is cut off`)
  }
})

test('every river reaches water, and the longest runs a kilometre or more', () => {
  const channel = (/** @type {number} */ tile) => tile === TILE.RIVER || tile === TILE.BRIDGE
  // Walked up every river from its mouth: the farthest any river tile is from water.
  const distance = new Float64Array(size * size).fill(Infinity)
  const queue = []

  // A river's mouth may be under the bridge of a road along the shore.
  for (const [x, y] of [...find(TILE.RIVER), ...find(TILE.BRIDGE)]) {
    if (AROUND.some(([dx, dy]) => isWater(at(x + dx, y + dy)))) {
      distance[y * size + x] = TILE_METERS
      queue.push([x, y])
    }
  }

  for (let next = 0; next < queue.length; next++) {
    const [x, y] = queue[next]

    for (const [dx, dy] of AROUND) {
      const nx = (x + dx + size) % size
      const ny = (y + dy + size) % size
      const far = distance[y * size + x] + Math.hypot(dx, dy) * TILE_METERS

      if (channel(at(nx, ny)) && far < distance[ny * size + nx]) {
        distance[ny * size + nx] = far
        queue.push([nx, ny])
      }
    }
  }

  const reached = find(TILE.RIVER).map(([x, y]) => distance[y * size + x])

  assert.ok(reached.every(Number.isFinite), 'a river reaches no water')
  assert.ok(Math.max(...reached) >= LONGEST_RIVER_LEAST,
    `the longest river runs ${Math.max(...reached).toFixed(0)} m`)
})

test('every bridge has water or a river on one axis and a way off on the other', () => {
  const wet = (/** @type {number} */ tile) => isWater(tile) || tile === TILE.RIVER

  for (const [x, y] of find(TILE.BRIDGE)) {
    const crossesNorthSouth = (wet(at(x - 1, y)) || wet(at(x + 1, y)))
      && !wet(at(x, y - 1)) && !wet(at(x, y + 1))
    const crossesEastWest = (wet(at(x, y - 1)) || wet(at(x, y + 1)))
      && !wet(at(x - 1, y)) && !wet(at(x + 1, y))
    const diagonal = AROUND.filter(([dx, dy]) => !wet(at(x + dx, y + dy))).length >= 2

    assert.ok(
      crossesNorthSouth || crossesEastWest || diagonal,
      `bridge at (${x}, ${y}) spans nothing`,
    )
  }
})

test('every field lies within a short walk of a settlement, outside its walls', () => {
  // Measured from the settlement's wall: a field's middle is at most the nearest a field
  // stands and the spread past it out, and the field reaches half its own size beyond.
  const reach = NEAREST_FIELD + FIELD_SPREAD + FIELD_LEAST
    + Math.max(FIELD_SIZES.wide, FIELD_SIZES.deep)

  for (const [x, y] of find(TILE.FARMLAND)) {
    const near = settlements.some((place) => {
      const { halfX, halfY } = halves(place)

      return Math.hypot(
        Math.max(0, Math.abs(nearestWrappedDelta(x, place.x, size)) - halfX),
        Math.max(0, Math.abs(nearestWrappedDelta(y, place.y, size)) - halfY),
      ) < reach
    })

    assert.ok(near, `field at (${x}, ${y}) belongs to no settlement`)
  }
})

test('biomes fall in bands: ice toward the pole, jungle and desert toward the equator', () => {
  /** @type {Record<number, number[]>} */
  const latitudes = {}

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      (latitudes[grid[y * size + x]] ??= []).push(Math.abs(y / size - 0.5) * 2)
    }
  }

  const mean = (/** @type {number} */ tile) =>
    latitudes[tile].reduce((sum, value) => sum + value, 0) / latitudes[tile].length

  assert.ok(mean(TILE.SNOWFIELD) > mean(TILE.TUNDRA), 'snow should lie poleward of tundra')
  assert.ok(mean(TILE.TUNDRA) > mean(TILE.TAIGA), 'tundra should lie poleward of taiga')
  assert.ok(mean(TILE.TAIGA) > mean(TILE.WOODLAND), 'taiga should lie poleward of woodland')
  assert.ok(mean(TILE.WOODLAND) > mean(TILE.DESERT), 'woodland should lie poleward of desert')
  assert.ok(mean(TILE.DESERT) > mean(TILE.JUNGLE), 'desert should lie poleward of jungle')
  assert.ok(Math.min(...latitudes[TILE.SNOWFIELD]) > 0.55, 'no snowfield near the equator')
  assert.ok(Math.max(...latitudes[TILE.JUNGLE]) < 0.5, 'no jungle near the pole')
})

test('every named place stands on its own tile and no two share a name', () => {
  const names = new Set(map.places.map((place) => place.name))
  const spots = new Set(map.places.map((place) => `${place.x},${place.y}`))

  assert.equal(names.size, map.places.length)
  assert.equal(spots.size, map.places.length)

  for (const place of map.places) {
    assert.ok(at(place.x, place.y) >= TILE.TOWN, `${place.name} has no landmark tile under it`)
  }
})
