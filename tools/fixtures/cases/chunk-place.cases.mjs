// @ts-check

import { chunkPlace, inChunk, standingPlace } from '../../../renderer/chunk-place.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { cross } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 5141

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 5.3
const DRAWN = 24

/** Sides of a chunk, in tiles, and of a tile, in meters, as `[chunkTiles, tileSizeMeters]`. */
const SIZES = [[8, 10], [6, 4], [32, 10]]

/** Chunks, as `[column, row]`: the first, others, and ones on the far side of zero. */
const CHUNKS = [[0, 0], [1, 2], [2, 0], [-1, -1], [-3, 4]]

/** Heights, in tiles. */
const HEIGHTS = [0, -0, 0.289, -1.2, NaN]

/** Places on and either side of the edges of chunks 8 tiles wide, on both sides of zero. */
const EDGES = cross(
  [0, -0, 7.999999, 8, 8.000001, 15.999999, 16, -0.000001, -8, -8.000001, NaN, Infinity],
  [0, 8, -0.5],
)

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/chunk-place.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { widthTiles } = world.manifest
    const places = [...ODD_PLACES, ...placesOver(widthTiles, STEP, SEED_PLACES, DRAWN)]
    const sized = (/** @type {number} */ chunkTiles, /** @type {number} */ tileSizeMeters) =>
      ({ chunkTiles, tileSizeMeters })
    const calls = cross(SIZES, CHUNKS, [...places, ...EDGES]).map(([size, chunk, place]) => [
      .../** @type {number[]} */ (size), .../** @type {number[]} */ (chunk),
      .../** @type {number[]} */ (place),
    ])

    return {
      groups: {
        chunkPlace: table(
          (chunkTiles, tileSizeMeters, cx, cy, x, y, height) =>
            chunkPlace(sized(chunkTiles, tileSizeMeters), cx, cy, x, y, height),
          calls.flatMap((call, index) => [[...call, HEIGHTS[index % HEIGHTS.length]]]),
        ),
        standingPlace: table(
          (chunkTiles, tileSizeMeters, cx, cy, x, y) =>
            standingPlace(sized(chunkTiles, tileSizeMeters), sampler, cx, cy, x, y),
          calls,
        ),
        inChunk: table(
          (chunkTiles, tileSizeMeters, cx, cy, x, y) =>
            inChunk(sized(chunkTiles, tileSizeMeters), cx, cy, x, y),
          calls,
        ),
      },
    }
  },
}
