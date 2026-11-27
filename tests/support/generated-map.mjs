// @ts-check

// The committed map as the generator makes it, with the lookups the worldgen tests share.

import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { generateWorldMap, readConfig } from '../../tools/worldgen/generate.mjs'
import { TILE } from '../../tools/worldgen/tiles.mjs'

export const map = generateWorldMap()
export const size = map.width
export const grid = new Uint8Array(Buffer.from(map.world, 'base64'))

/** Side of a tile, in meters, as the world config has it. */
export const TILE_METERS = readConfig().tileSizeMeters

/** Square meters in a square kilometre. */
const M2_PER_KM2 = 1e6

/** The kinds of walled settlement. */
export const WALLED = ['town', 'village', 'castle', 'citadel']

/** The tiles that mark a walled settlement. */
export const SETTLED = new Set([TILE.TOWN, TILE.VILLAGE, TILE.KEEP, TILE.CITADEL_GATE,
  TILE.CITADEL_WEST, TILE.CITADEL_EAST])

/** The eight neighbours of a tile. */
export const AROUND = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]

/**
 * @param {number} x - Tile column, any whole number.
 * @param {number} y - Tile row, any whole number.
 * @returns {number} The tile there.
 */
export const at = (x, y) => grid[wrapIndex(y, size) * size + wrapIndex(x, size)]

/** The walled settlements. */
export const settlements = map.places.filter((place) => WALLED.includes(place.kind))

/** The lone landmarks: every place that is not walled. */
export const loneLandmarks = map.places.filter((place) => !WALLED.includes(place.kind))

/** The land's area, in square kilometres. */
export const landKm2 = grid.filter((tile) => tile > TILE.SHALLOWS).length
  * TILE_METERS * TILE_METERS / M2_PER_KM2

/**
 * @param {import('../../tools/worldgen/sites.mjs').Place} place - A place with a footprint.
 * @returns {{ halfX: number, halfY: number }} Half its footprint along the map's axes,
 *   in tiles. A lone landmark, turned any of eight ways, takes the square that holds it.
 */
export function halves(place) {
  const across = /** @type {any} */ (place.footprint).widthMeters / 2 / TILE_METERS
  const along = /** @type {any} */ (place.footprint).depthMeters / 2 / TILE_METERS

  if (!place.facing) {
    return { halfX: Math.hypot(across, along), halfY: Math.hypot(across, along) }
  }

  return place.facing === 'east' || place.facing === 'west'
    ? { halfX: along, halfY: across }
    : { halfX: across, halfY: along }
}

/**
 * @param {import('../../tools/worldgen/sites.mjs').Place} a - One place.
 * @param {import('../../tools/worldgen/sites.mjs').Place} b - Another.
 * @returns {number} The distance between the edges of their footprints (a settlement's
 *   wall), the nearest way round the map, in meters.
 */
export function wallGap(a, b) {
  const one = halves(a)
  const other = halves(b)
  const clearX = Math.abs(nearestWrappedDelta(a.x, b.x, size)) - one.halfX - other.halfX
  const clearY = Math.abs(nearestWrappedDelta(a.y, b.y, size)) - one.halfY - other.halfY

  return Math.hypot(Math.max(0, clearX), Math.max(0, clearY)) * TILE_METERS
}

/**
 * @param {number[]} a - One tile, `[x, y]`.
 * @param {number[]} b - Another.
 * @returns {number} Distance between their middles, the nearest way round, in meters.
 */
export function apart([ax, ay], [bx, by]) {
  return Math.hypot(nearestWrappedDelta(ax, bx, size), nearestWrappedDelta(ay, by, size))
    * TILE_METERS
}

/**
 * @param {number} x - Tile column.
 * @param {number} y - Tile row.
 * @param {number} meters - How far to look.
 * @returns {number} The distance from the tile's middle to the nearest road or bridge
 *   tile's middle, in meters, or infinity if none is within `meters`.
 */
export function toRoad(x, y, meters) {
  const reach = Math.ceil(meters / TILE_METERS)
  let nearest = Infinity

  for (let dy = -reach; dy <= reach; dy++) {
    for (let dx = -reach; dx <= reach; dx++) {
      const tile = at(x + dx, y + dy)

      if (tile === TILE.ROAD || tile === TILE.BRIDGE) {
        nearest = Math.min(nearest, Math.hypot(dx, dy) * TILE_METERS)
      }
    }
  }

  return nearest <= meters ? nearest : Infinity
}

/**
 * @param {number} tile - Tile number to look for.
 * @returns {number[][]} Every `[x, y]` holding that tile.
 */
export function find(tile) {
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
