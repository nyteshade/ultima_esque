// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { TILE } from './tiles.mjs'

/** Ground that can be put under the plough. */
const ARABLE = new Set([TILE.MEADOW, TILE.HEATH, TILE.SAVANNA])

/** How many fields each kind of settlement works. */
const FIELDS = new Map([['village', 4], ['town', 5], ['castle', 2], ['citadel', 4]])

/**
 * Lays out farmland around settlements.
 *
 * Each village, town and keep gets a few rectangular fields a short walk from its edge,
 * wherever the ground can be ploughed. Fields are kept square to the map, as fields are
 * to their neighbours, and never run over water, forest, hills or another settlement.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {import('./sites.mjs').Place[]} places - Named places on the map.
 * @param {number} seed - Generator seed.
 * @returns {number} How many tiles were turned into fields.
 */
export function ploughFields(grid, size, places, seed) {
  const rng = mulberry32(seed + 9700)
  let ploughed = 0

  for (const place of places) {
    const wanted = FIELDS.get(place.kind) ?? 0

    for (let field = 0, tries = 0; field < wanted && tries < wanted * 12; tries++) {
      const turn = rng() * Math.PI * 2
      const reach = 2.5 + rng() * 3.5
      const w = 2 + Math.floor(rng() * 3)
      const h = 2 + Math.floor(rng() * 2)
      const x0 = Math.round(place.x + Math.cos(turn) * reach - w / 2)
      const y0 = Math.round(place.y + Math.sin(turn) * reach - h / 2)
      const tiles = []

      for (let y = y0; y < y0 + h; y++) {
        for (let x = x0; x < x0 + w; x++) {
          tiles.push(wrapIndex(y, size) * size + wrapIndex(x, size))
        }
      }

      if (tiles.every((tile) => ARABLE.has(grid[tile]))) {
        for (const tile of tiles) {
          grid[tile] = TILE.FARMLAND
        }

        ploughed += tiles.length
        field++
      }
    }
  }

  return ploughed
}
