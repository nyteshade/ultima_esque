// @ts-check

import * as THREE from 'three'
import { farStandIn, STAND_INS, standInFor } from '../../../renderer/far-stand-ins.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { cross } from '../inputs.mjs'
import { CHUNK_TILES, drawnRecords } from '../land-world.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn records. */
const SEED_TREES = 5111

/** How many records are drawn for each chunk asked about. */
const PER_CHUNK = 12

/** Chunks asked about, as `[column, row]`: the map's own, and ones the lookups wrap. */
const CHUNKS = [...cross([0, 1, 2], [0, 1, 2]), [3, 0], [5, 7]]

/** Sides of a tile, in meters: Meridian's and a smaller one. */
const TILE_SIZES = [10, 4]

/**
 * Model IDs: every tree of Meridian, things with no stand-in, and names that are near.
 * `conifer_snow_a` must take the snowy stand-in, not the plain conifer's listed after it.
 */
const IDS = [
  'conifer_a', 'conifer_b', 'conifer_snow_a', 'broadleaf_a', 'broadleaf_b', 'jungle_a',
  'acacia_a', 'palm_a', 'fern_a', 'cactus_a', 'kelp_a', 'shrub_a', 'boulder_a', 'deadtree_a',
  'Conifer', 'a_palm_in_the_jungle', '',
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/far-stand-ins.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const records = drawnRecords(SEED_TREES, PER_CHUNK * CHUNKS.length)
    const color = new THREE.Color()

    return {
      chunkTiles: CHUNK_TILES,
      groups: {
        standInFor: table((id) => {
          const kind = standInFor(id)

          return kind ? { shape: kind.shape, height: kind.height, color: kind.color } : null
        }, IDS.map((id) => [id])),
        // The colour is worked out as `chunk-far-props.js` does: the hex text made linear
        // by three.js, then made lighter or darker by the tree's tint.
        farStandIn: table((tileSizeMeters, kind, cx, cy, localX, localZ, scale, tint) => {
          const tree = farStandIn(
            { chunkTiles: CHUNK_TILES, tileSizeMeters }, sampler, cx, cy,
            { localX, localZ, scale, tint }, STAND_INS[kind],
          )

          color.set(tree.color).multiplyScalar(tree.tint)

          return {
            x: tree.x, y: tree.y, z: tree.z, size: tree.size, red: color.r, green: color.g,
            blue: color.b,
          }
        }, records.map(([localX, localZ, , scale, tint], index) => [
          TILE_SIZES[index % 5 === 2 ? 1 : 0], index % STAND_INS.length,
          ...CHUNKS[Math.floor(index / PER_CHUNK)], localX, localZ, scale, tint,
        ])),
      },
    }
  },
}
