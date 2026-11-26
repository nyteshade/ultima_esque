// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import { nearestWrappedDelta, wrapIndex } from '../shared/wrap.mjs'
import { generateWorldMap } from '../tools/worldgen/generate.mjs'
import { TILE, isWater } from '../tools/worldgen/tiles.mjs'

const map = generateWorldMap()
const size = map.width
const grid = new Uint8Array(Buffer.from(map.world, 'base64'))
const at = (/** @type {number} */ x, /** @type {number} */ y) =>
  grid[wrapIndex(y, size) * size + wrapIndex(x, size)]
const AROUND = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]
const SETTLED = new Set([TILE.TOWN, TILE.VILLAGE, TILE.KEEP, TILE.CITADEL_GATE,
  TILE.CITADEL_WEST, TILE.CITADEL_EAST])

/**
 * @param {number} tile - Tile number to count.
 * @returns {number[][]} Every `[x, y]` holding that tile.
 */
function find(tile) {
  const found = []

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      if (grid[y * size + x] === tile) {
        found.push([x, y])
      }
    }
  }

  return found
}

test('the map is the same every time it is generated', () => {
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

test('every field lies within a short walk of a settlement', () => {
  const settlements = map.places.filter((place) =>
    ['town', 'village', 'castle', 'citadel'].includes(place.kind))

  for (const [x, y] of find(TILE.FARMLAND)) {
    const near = settlements.some((place) => Math.hypot(
      nearestWrappedDelta(x, place.x, size),
      nearestWrappedDelta(y, place.y, size),
    ) < 10)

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
