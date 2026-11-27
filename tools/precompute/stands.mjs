// @ts-check

import { bilinearWrapped } from '../../shared/grid.mjs'
import { fbm, smoothstep } from '../../shared/noise.mjs'
import { distanceTo } from '../worldgen/distance-to.mjs'

// How trees stand over their ground. A prop marked `stand: forest` in the catalog has a
// closed stand's density, which holds in the body of a forest; toward the forest's edge,
// where light comes in from the side, it opens into woodland, and here and there in the
// body a clearing opens. A prop marked `stand: fringe` grows on the open ground just
// outside a forest, thinning away from its edge: the scattered trees of a wood's margin.

/**
 * How far into a forest its trees close into a full stand, in tiles: five, 50 m, the
 * belt of open woodland along a forest's edge where light comes in from the side.
 */
export const FOREST_EDGE_TILES = 5

/**
 * The share of a closed stand's trees that stand at the very edge of the forest: a
 * third, open woodland with crowns apart.
 */
export const EDGE_SHARE = 1 / 3

/**
 * Clearings in the body of a forest: glades where a tree fell or the ground is wet, 20 to
 * 60 m across, from noise about 8 tiles from one to the next. Where the noise passes the
 * first figure a clearing begins, by the second it is open, and in it a tenth of the
 * trees stand. About one twelfth of a forest is clearing.
 */
export const CLEARING = Object.freeze({
  wavelengthTiles: 8, octaves: 3, from: 0.3, open: 0.42, keeps: 0.1,
})

/**
 * How far out from a forest's edge scattered trees grow, in tiles: four, 40 m, thinning
 * from the edge to none.
 */
export const FRINGE_TILES = 4

/**
 * Works out how thick each stand is over the map.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile terrain.
 * @param {any} catalog - The parsed terrain catalog.
 * @param {{ seed: number }} config - World config.
 * @returns {(stand: string | undefined, px: number, py: number) => number} How much of a
 *   prop's density stands at a point, in tiles, 0–1: 1 for a prop with no stand.
 */
export function standsOf(classified, catalog, config) {
  const { size, terrainIds, terrainIndex } = classified
  const forest = terrainIds.map((id) => (catalog.terrains[id].props ?? [])
    .some((/** @type {any} */ prop) => prop.stand === 'forest'))
  const inForest = (/** @type {number} */ i) => forest[terrainIndex[i]]
  const inward = distanceTo((i) => !inForest(i), size, FOREST_EDGE_TILES, inForest)
  const outward = distanceTo(inForest, size, FRINGE_TILES, (i) => !inForest(i))
  const cycles = Math.max(1, Math.round(size / CLEARING.wavelengthTiles))
  // Each tile's figure is its center's, half a tile in from its corner, where the
  // fields below are sampled from.
  const depth = Float32Array.from(inward, (value) => Math.min(value, FOREST_EDGE_TILES))
  const away = Float32Array.from(outward, (value) => Math.min(value, FRINGE_TILES))

  return (stand, px, py) => {
    if (stand === 'forest') {
      const edge = EDGE_SHARE + (1 - EDGE_SHARE)
        * smoothstep(0, FOREST_EDGE_TILES, bilinearWrapped(depth, size, px - 0.5, py - 0.5))
      const glade = fbm(px / size, py / size, cycles, CLEARING.octaves, config.seed + 4242)

      return edge * (1 - (1 - CLEARING.keeps) * smoothstep(CLEARING.from, CLEARING.open, glade))
    }

    if (stand === 'fringe') {
      return 1 - smoothstep(0, FRINGE_TILES, bilinearWrapped(away, size, px - 0.5, py - 0.5))
    }

    return 1
  }
}
