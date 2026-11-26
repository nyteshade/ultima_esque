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
 * Loads one map's grid as described by a tile table's map settings.
 *
 * @param {any} tileTable - A parsed tile table.
 * @param {string} mapId - Which entry of `tileTable.maps` to load.
 * @param {string} root - Project root that `source.path` is relative to.
 * @returns {Promise<{ grid: Uint8Array, size: number, map: any, data: any, raw: Buffer }>}
 *   The grid, its size, the map settings, the parsed source document and its raw bytes.
 */
export async function loadMapGrid(tileTable, mapId, root) {
  const map = tileTable.maps.find((/** @type {any} */ entry) => entry.id === mapId)

  if (!map) {
    throw new Error(`Tile table for ${tileTable.game} has no map "${mapId}"`)
  }

  const { source } = map

  if (source.width !== source.height) {
    throw new Error(`Map "${mapId}" is ${source.width}x${source.height}; only square maps work`)
  }

  const raw = await readFile(path.join(root, source.path))
  const data = JSON.parse(raw.toString('utf8'))

  if (typeof own(data, source.key) !== 'string') {
    throw new Error(`${source.path} has no string key "${source.key}"`)
  }

  const grid = decodeGrid(own(data, source.key), source.width, source.height)

  return { grid, size: source.width, map, data, raw }
}
