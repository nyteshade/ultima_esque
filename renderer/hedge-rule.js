// @ts-check

// Imported by a relative path, unlike the rest of the renderer, so that this file loads
// under Node as well and the rule can be tested there.
import { hashInts } from '../shared/rng.mjs'

/**
 * Says which edges of a field tile have a hedge along them.
 *
 * Farmland is laid out in plots two tiles across. A hedge runs along every line between
 * two plots where there is field on both sides, with a gap left about one tile in three
 * for a gate, so that no field is shut in. Both the picture of the hedges and the
 * collision against them ask here.
 *
 * @param {(tx: number, ty: number) => boolean} tilled - True for a tile of farmland.
 * @param {number} tx - Tile column.
 * @param {number} ty - Tile row.
 * @returns {{ west: boolean, north: boolean }} Whether a hedge runs along the tile's west
 *   edge and along its north edge.
 */
export function hedgesAt(tilled, tx, ty) {
  if (!tilled(tx, ty) || hashInts(tx, ty, 5501) % 3 === 0) {
    return { west: false, north: false }
  }

  return {
    west: tx % 2 === 0 && tilled(tx - 1, ty),
    north: ty % 2 === 0 && tilled(tx, ty - 1),
  }
}
