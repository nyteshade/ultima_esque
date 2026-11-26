// @ts-check

import {
  FROSTED, FULLY_SUNK, isEvergreen, LEAF_CASTS, LEAF_SHADOW_FROM, leafTint, NEEDLE_CASTS,
  PROP_SINK, propInstance, SOLID_SHADOW_FROM,
} from '../../../renderer/prop-instances.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { cross } from '../inputs.mjs'
import { CHUNK_TILES, drawnRecords } from '../land-world.mjs'
import { createRulesWorld, TERRAIN_IDS } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn records, one per group. */
const SEED_PLACED = 5101
const SEED_TINTS = 5102

/** How many records are drawn for each chunk asked about, and for the leaf tints. */
const PER_CHUNK = 40
const TINTS = 6

/**
 * Chunks asked about, as `[column, row]`: the nine of the map, and ones past its last
 * column and row, which the lookups wrap round to the first.
 */
const CHUNKS = [...cross([0, 1, 2], [0, 1, 2]), [3, 0], [0, 3], [5, 7]]

/**
 * Sides of a tile, in meters: Meridian's, a smaller one, and one large enough that the
 * made-up world's seabed lies deeper than the light reaches.
 */
const TILE_SIZES = [10, 4, 40]

/** Records on a chunk's corner and at its far edge, plain and at the limits of size and tint. */
const EDGE_RECORDS = [
  [0, 0, 0, 0, 0.5], [65535 / 65536, 65535 / 65536, 255 / 256, 4, 1.5], [0.5, 0.5, 0.5, 1, 1],
]

/** Model IDs: every tree of Meridian, things that are not trees, and names that are near. */
const IDS = [
  'conifer_a', 'conifer_b', 'conifer_snow_a', 'broadleaf_a', 'jungle_a', 'acacia_a', 'palm_a',
  'fern_a', 'cactus_a', 'kelp_a', 'shrub_a', 'boulder_a', 'Conifer', 'a_palm_tree', '',
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/prop-instances.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const snow = TERRAIN_IDS.indexOf('snow')
    const records = drawnRecords(SEED_PLACED, PER_CHUNK * CHUNKS.length)
    const placed = CHUNKS.flatMap(([cx, cy], chunk) => [
      ...EDGE_RECORDS,
      ...records.slice(chunk * PER_CHUNK, (chunk + 1) * PER_CHUNK),
    ].map((record, index) => [
      TILE_SIZES[index % 7 === 3 ? 1 : index % 7 === 5 ? 2 : 0], index % 5 !== 4, cx, cy,
      ...record, index % 3 === 0,
    ]))

    return {
      chunkTiles: CHUNK_TILES,
      groups: {
        propInstance: covering('propInstance', table(
          (tileSizeMeters, snowy, cx, cy, localX, localZ, rotation, scale, tint, leafy) =>
            propInstance(
              { chunkTiles: CHUNK_TILES, tileSizeMeters },
              sampler,
              snowy ? snow : -1,
              cx,
              cy,
              { model: 0, localX, localZ, rotation, scale, tint },
              leafy,
            ),
          placed,
        ), {
          'a prop stands on dry ground': [100, (prop, [, , , , , , , , tint]) =>
            prop.red === tint],
          'a prop lies part of the way down to the dark': [20, (prop, [, snowy, , , , , , , tint]) =>
            prop.red < tint && prop.red > tint * 0.2001 && !snowy],
          'a prop lies as deep as the light fails': [5, (prop) => prop.y <= -9.05],
          'a bare prop is dusted with snow': [10, (prop, [, , , , , , , , tint]) =>
            prop.red === tint * 1.75],
          'a tree in the snow is not dusted': [5, (prop, [, snowy, cx, cy, x, z, , , tint, leafy]) =>
            leafy && snowy && prop.red === tint
            && sampler.terrainAt((cx + x) * CHUNK_TILES, (cy + z) * CHUNK_TILES) === snow],
          'the manifest has no snow to dust with': [3, (prop, [, snowy, cx, cy, x, z, , , , leafy]) =>
            !leafy && !snowy
            && sampler.terrainAt((cx + x) * CHUNK_TILES, (cy + z) * CHUNK_TILES) === snow],
        }),
        leafTint: table(
          (rotation, tint, evergreen) => leafTint({ rotation, tint }, evergreen),
          cross(
            Array.from({ length: 256 }, (_, turn) => turn / 256),
            [1, ...drawnRecords(SEED_TINTS, TINTS).map((record) => record[4])].slice(0, 3),
            [true, false],
          ),
        ),
        isEvergreen: table(isEvergreen, IDS.map((id) => [id])),
        figures: table(() => ({
          needleCasts: NEEDLE_CASTS,
          leafCasts: LEAF_CASTS,
          frosted: FROSTED,
          propSink: PROP_SINK,
          fullySunk: FULLY_SUNK,
          solidShadowFrom: SOLID_SHADOW_FROM,
          leafShadowFrom: LEAF_SHADOW_FROM,
        }), [[]]),
      },
    }
  },
}
