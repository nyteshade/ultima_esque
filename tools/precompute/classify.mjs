// @ts-check

import { own } from '../../shared/own.mjs'

/** Walk classes in the order their index is stored in the world file. */
export const WALK_CLASSES = Object.freeze(['open', 'slow', 'verySlow', 'blocked', 'swim'])

/** Index of the `blocked` walk class. */
export const BLOCKED = 3

/** Index of the `swim` walk class: water, which is crossed along the seabed. */
export const SWIM = 4

/**
 * @typedef {object} Classified
 * @property {number} size - Map width and height, in tiles.
 * @property {string[]} terrainIds - Catalog terrain IDs. A terrain's index is its position.
 * @property {Uint8Array} terrainIndex - Terrain index for every tile.
 * @property {Uint8Array} walkClass - Index into `WALK_CLASSES` for every tile.
 * @property {number[]} tileCounts - How many tiles each terrain covers.
 * @property {{ x: number, y: number, kind: string, part?: string }[]} landmarkTiles
 * @property {{ x: number, y: number }[]} bridgeTiles
 */

/**
 * Maps every tile number through the tile table. Stops on any unknown number.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @param {any} tileTable - A parsed tile table.
 * @param {any} catalog - The parsed terrain catalog.
 * @returns {Classified} Per-tile terrain and rules.
 */
export function classifyGrid(grid, size, tileTable, catalog) {
  const terrainIds = Object.keys(catalog.terrains)
  /** @type {(undefined | { terrain: number, walk: number, entry: any })[]} */
  const lookup = new Array(256)

  for (const [number, entry] of Object.entries(tileTable.tiles)) {
    const terrain = terrainIds.indexOf(entry.terrain)
    const walk = WALK_CLASSES.indexOf(entry.walk)

    if (terrain < 0) {
      throw new Error(`Tile ${number} uses terrain "${entry.terrain}", missing from the catalog`)
    }

    if (entry.landmark && !own(catalog.landmarks, entry.landmark)) {
      throw new Error(`Tile ${number} uses landmark "${entry.landmark}", missing from the catalog`)
    }

    lookup[Number(number)] = { terrain, walk, entry }
  }

  const terrainIndex = new Uint8Array(size * size)
  const walkClass = new Uint8Array(size * size)
  const tileCounts = terrainIds.map(() => 0)
  const landmarkTiles = []
  const bridgeTiles = []

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const i = y * size + x
      const found = lookup[grid[i]]

      if (!found) {
        throw new Error(
          `Tile number ${grid[i]} at (${x}, ${y}) is not in the ${tileTable.game} tile table`,
        )
      }

      terrainIndex[i] = found.terrain
      walkClass[i] = found.walk
      tileCounts[found.terrain]++

      if (found.entry.landmark) {
        landmarkTiles.push({ x, y, kind: found.entry.landmark, part: found.entry.landmarkPart })
      }

      if (found.entry.terrain === 'bridge') {
        bridgeTiles.push({ x, y })
      }
    }
  }

  return { size, terrainIds, terrainIndex, walkClass, tileCounts, landmarkTiles, bridgeTiles }
}
