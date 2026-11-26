// @ts-check

import { hedgeRuns } from '../../../renderer/hedge-runs.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { cross } from '../inputs.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/**
 * How the map is cut into chunks and which are asked about, as `[chunkTiles, columns]`:
 * every chunk of the map and one more each way, which the lookups wrap round to the first
 * while the tile numbers, and so the hedges' heights and gates, go on counting.
 */
const CUTS = [[8, 4], [6, 5], [24, 2], [5, 5]]

/** Sides of a tile, in meters: Meridian's and a smaller one. */
const TILE_SIZES = [10, 4]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/hedge-runs.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const span = (/** @type {number} */ count) => Array.from({ length: count }, (_, index) => index)
    const noFarmland = manifest.terrains.map((/** @type {{ id: string }} */ terrain) =>
      ({ id: terrain.id === 'farmland' ? 'fallow' : terrain.id }))

    return {
      groups: {
        hedgeRuns: covering('hedgeRuns', table(
          (chunkTiles, tileSizeMeters, cx, cy) =>
            hedgeRuns({ ...manifest, chunkTiles, tileSizeMeters }, sampler, cx, cy),
          CUTS.flatMap(([chunkTiles, columns]) =>
            cross(TILE_SIZES.slice(0, chunkTiles === 8 ? 2 : 1), span(columns), span(columns))
              .map(([size, cx, cy]) => [chunkTiles, size, cx, cy])),
        ), {
          'a chunk has no hedges': [10, (runs) => runs.length === 0],
          'a chunk has hedges': [20, (runs) => runs.length > 0],
          'a hedge runs north to south': [10, (runs) =>
            runs.some((/** @type {any} */ run) => run.turn !== 0)],
          'a hedge runs east to west': [10, (runs) =>
            runs.some((/** @type {any} */ run) => run.turn === 0)],
        }),
        hedgesWithoutFarmland: table(
          (cx, cy) =>
            hedgeRuns({ ...manifest, chunkTiles: 8, terrains: noFarmland }, sampler, cx, cy),
          cross(span(3), span(3)),
        ),
      },
    }
  },
}
