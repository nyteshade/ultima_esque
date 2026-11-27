// @ts-check

import { readFile } from 'node:fs/promises'
import path from 'node:path'
import { own } from '../../shared/own.mjs'

/**
 * Decodes a base64 tile grid and checks its size.
 *
 * @param {string} base64 - The encoded grid.
 * @param {number} width - Expected width, in tiles.
 * @param {number} height - Expected height, in tiles.
 * @returns {Uint8Array} Row-major tile numbers. Tile at (x, y) is byte `y * width + x`.
 */
export function decodeGrid(base64, width, height) {
  const bytes = new Uint8Array(Buffer.from(base64, 'base64'))

  if (bytes.length !== width * height) {
    throw new Error(
      `Grid decodes to ${bytes.length} bytes, expected ${width * height} (${width}x${height})`,
    )
  }

  return bytes
}

/**
 * Loads one map's grid as described by a tile table's map settings, at the size the world
 * config gives it. The config is the one place a world's size is set; the map document
 * is checked against it.
 *
 * @param {any} tileTable - A parsed tile table.
 * @param {string} mapId - Which entry of `tileTable.maps` to load.
 * @param {string} root - Project root that `source.path` is relative to.
 * @param {number} mapTiles - Width and height of the map, in tiles: `mapTiles` in the
 *   world config.
 * @returns {Promise<{ grid: Uint8Array, size: number, map: any, data: any, raw: Buffer }>}
 *   The grid, its size, the map settings, the parsed source document and its raw bytes.
 * @throws {Error} When the map is missing, its document says another size, or its grid
 *   does not decode to the size.
 */
export async function loadMapGrid(tileTable, mapId, root, mapTiles) {
  const map = tileTable.maps.find((/** @type {any} */ entry) => entry.id === mapId)

  if (!map) {
    throw new Error(`Tile table for ${tileTable.game} has no map "${mapId}"`)
  }

  if (!Number.isInteger(mapTiles) || mapTiles < 1) {
    throw new Error(
      `The world config's mapTiles is ${mapTiles}, expected a whole number of 1 or more`,
    )
  }

  const { source } = map
  const raw = await readFile(path.join(root, source.path))
  const data = JSON.parse(raw.toString('utf8'))

  if (typeof own(data, source.key) !== 'string') {
    throw new Error(`${source.path} has no string key "${source.key}"`)
  }

  for (const side of ['width', 'height']) {
    if (own(data, side) !== undefined && own(data, side) !== mapTiles) {
      throw new Error(
        `${source.path} is a map ${own(data, side)} tiles in ${side}; the world config's `
        + `mapTiles is ${mapTiles}. Run npm run worldgen to survey it at that size.`,
      )
    }
  }

  const grid = decodeGrid(own(data, source.key), mapTiles, mapTiles)

  return { grid, size: mapTiles, map, data, raw }
}
