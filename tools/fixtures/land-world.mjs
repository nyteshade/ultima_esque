// @ts-check

import { decodePropRecord, PROP_RECORD_BYTES } from '../../shared/prop-record.mjs'
import { mulberry32 } from '../../shared/rng.mjs'
import { encodeValue } from './encode.mjs'
import { createRulesWorld, TERRAIN_IDS } from './rules-world.mjs'

/** Side of one chunk of the made-up world, in tiles: three chunks each way. */
export const CHUNK_TILES = 8

/** Each vertex stores its four strongest terrains. Mirrors `shared/world-loader.mjs`. */
const MATERIALS_PER_VERTEX = 4

/** A byte holds this many values. */
const BYTE_VALUES = 256

/**
 * Stretches of road laid over the made-up world, as `[column, row, columns, rows]`: a
 * road right across the map and one right down it (a crossroads, and both cross the
 * seams), a second down the map's last column (a crossroads on the seam) with a stub
 * beside it over the seam (two junctions side by side across it), a branch off the long
 * road (a fork) that bends (a corner, which is no junction) and then steps sideways as it
 * goes, and a road two tiles wide (junction tiles side by side and one above another).
 */
const ROADS = [
  [0, 4, 24, 1], [5, 0, 1, 24], [23, 0, 1, 24], [0, 0, 1, 4], [12, 4, 1, 6], [12, 9, 5, 1],
  [17, 10, 2, 1], [19, 11, 2, 1], [2, 14, 19, 2],
]

/**
 * Builds the made-up world with roads laid over it, for the rule of where signposts
 * stand: the made-up world's own country has no three roads that meet.
 *
 * @returns {import('../../shared/world-loader.mjs').World} The world.
 */
export function createRoadWorld() {
  const world = createRulesWorld()
  const { verticesPerTile, vertexWidth } = world.manifest
  const road = TERRAIN_IDS.indexOf('road')

  for (const [column, row, columns, rows] of ROADS) {
    for (let iy = row * verticesPerTile; iy < (row + rows) * verticesPerTile; iy++) {
      for (let ix = column * verticesPerTile; ix < (column + columns) * verticesPerTile; ix++) {
        world.materialIds[(iy * vertexWidth + ix) * MATERIALS_PER_VERTEX] = road
      }
    }
  }

  return world
}

/**
 * Writes a made-up world's grids as a fixture carries them, for a reader to rebuild it.
 *
 * @param {import('../../shared/world-loader.mjs').World} world - The world.
 * @returns {unknown} Its sizes and grids, encoded.
 */
export function worldEntry(world) {
  const { manifest } = world

  return encodeValue({
    widthTiles: manifest.widthTiles,
    heightTiles: manifest.heightTiles,
    tileSizeMeters: manifest.tileSizeMeters,
    seaLevel: manifest.seaLevel,
    vertexWidth: manifest.vertexWidth,
    vertexHeight: manifest.vertexHeight,
    verticesPerTile: manifest.verticesPerTile,
    terrains: manifest.terrains.map((/** @type {{ id: string }} */ terrain) => terrain.id),
    heights: world.heights,
    blocked: world.blocked,
    speed: world.speed,
    materialIds: world.materialIds,
  })
}

/**
 * Draws prop records as the world file holds them, so every value is one a record can
 * have: positions in 65536ths of a chunk, turns in 256ths, sizes and tints from a byte.
 *
 * @param {number} seed - Seed for the draws. Use a different one per group.
 * @param {number} count - How many records to draw.
 * @returns {number[][]} `[localX, localZ, rotation, scale, tint]` for each record.
 */
export function drawnRecords(seed, count) {
  const random = mulberry32(seed)
  const bytes = new Uint8Array(PROP_RECORD_BYTES)
  const view = new DataView(bytes.buffer)

  return Array.from({ length: count }, () => {
    bytes.forEach((_, index) => {
      bytes[index] = Math.floor(random() * BYTE_VALUES)
    })

    const record = decodePropRecord(view, 0)

    return [record.localX, record.localZ, record.rotation, record.scale, record.tint]
  })
}

/**
 * Fills in the rest of what the manifest says of a landmark, for the settlements picked
 * out of the made-up world: a model, a name, how it is turned and how high it stands.
 *
 * @param {{ kind: string, x: number, y: number }[]} settlements - From `settlements`.
 * @param {{ heightAt: (tx: number, ty: number) => number }} sampler - World lookups.
 * @returns {any[]} The landmarks, as a manifest lists them.
 */
export function asLandmarks(settlements, sampler) {
  return settlements.map((settlement, index) => ({
    ...settlement,
    model: settlement.kind === 'castle' ? 'keep' : settlement.kind,
    name: `Place ${index}`,
    // A different turn for each, the first not turned at all and one turned backwards.
    rotation: index === 3 ? -2.5 : index * 0.7,
    height: sampler.heightAt(settlement.x, settlement.y),
  }))
}
