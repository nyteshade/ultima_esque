// @ts-check

import { signpostSites } from '../../../renderer/signpost-sites.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { cross } from '../inputs.mjs'
import { createRoadWorld, worldEntry } from '../land-world.mjs'
import { table } from '../table.mjs'

/**
 * How the map is cut into chunks and which are asked about, as `[chunkTiles, columns]`:
 * every chunk of the map and one more each way, which the lookups wrap round to the first.
 */
const CUTS = [[8, 4], [6, 5], [24, 2], [5, 5]]

/** Sides of a tile, in meters: Meridian's and a smaller one. */
const TILE_SIZES = [10, 4]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/signpost-sites.js',
  tracked: true,
  build() {
    const world = createRoadWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const span = (/** @type {number} */ count) => Array.from({ length: count }, (_, index) => index)
    const noRoad = manifest.terrains.map((/** @type {{ id: string }} */ terrain) =>
      ({ id: terrain.id === 'road' ? 'track' : terrain.id }))
    const arms = (/** @type {number} */ count) => (/** @type {any[]} */ posts) =>
      posts.some((post) => post.ways.length === count)

    return {
      world: worldEntry(world),
      groups: {
        signpostSites: covering('signpostSites', table(
          (chunkTiles, tileSizeMeters, cx, cy) =>
            signpostSites({ ...manifest, chunkTiles, tileSizeMeters }, sampler, cx, cy),
          CUTS.flatMap(([chunkTiles, columns]) =>
            cross(TILE_SIZES.slice(0, chunkTiles === 8 ? 2 : 1), span(columns), span(columns))
              .map(([size, cx, cy]) => [chunkTiles, size, cx, cy])),
        ), {
          'a chunk has no post': [20, (posts) => posts.length === 0],
          'a post stands where three roads meet': [10, arms(3)],
          'a post stands at a crossroads': [4, arms(4)],
          'a chunk has more posts than one': [2, (posts) => posts.length > 1],
        }),
        signpostsWithoutRoads: table(
          (cx, cy) =>
            signpostSites({ ...manifest, chunkTiles: 8, terrains: noRoad }, sampler, cx, cy),
          cross(span(3), span(3)),
        ),
      },
    }
  },
}
