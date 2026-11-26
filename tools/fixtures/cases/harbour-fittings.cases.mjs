// @ts-check

import {
  ANGLER_AT, ANGLER_LOOK, beamSweep, GULL_PERCH, GULL_POSTS, gullShift, gullTurn, harbourSite,
  KEEPER_LOOK, KEEPER_TURN, PIER_LANTERN_AT, PIER_LANTERN_SIZE, ROD,
} from '../../../renderer/harbour-fittings.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { cross } from '../inputs.mjs'
import { CHUNK_TILES } from '../land-world.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 5131

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 1.5
const DRAWN = 40

/** Sides of a tile, in meters: Meridian's and a smaller one. */
const TILE_SIZES = [10, 4]

/** Heights of the sea, in tiles, that move the line a lighthouse's ground must be above. */
const SEA_LEVELS = [0, 0.2, -0.2]

/** Times of a frame, in seconds: none, ordinary ones, a long session and odd ones. */
const TIMES = [0, 0.016, 0.5, 1, 2.5, 4.245, 8.49, 10, 59.99, 3600.25, 86400, -1, NaN]

/**
 * How brightly the lamps glow: by day, on and either side of the faintest beam that is
 * drawn (0.005 over 0.11), up to and past full, and not a number.
 */
const LAMPS = [0, -0, 0.04, 0.045454545454545456, 0.0455, 0.05, 0.5, 1, 1.0001, 1.6, -0.2, NaN]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/harbour-fittings.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { widthTiles } = world.manifest
    const places = [...ODD_PLACES, ...placesOver(widthTiles, STEP, SEED_PLACES, DRAWN)]
    const chunkOf = (/** @type {number} */ tile) =>
      (Number.isFinite(tile) ? Math.floor(tile / CHUNK_TILES) : 0)

    return {
      chunkTiles: CHUNK_TILES,
      groups: {
        harbourSite: covering('harbourSite', table(
          (tileSizeMeters, seaLevel, kind, x, y, cx, cy) => harbourSite(
            { ...world.manifest, chunkTiles: CHUNK_TILES, tileSizeMeters, seaLevel },
            sampler,
            { kind, x, y },
            cx,
            cy,
          ),
          [
            ...cross(['town', 'village', 'castle'], places).map(([kind, place]) =>
              [TILE_SIZES[0], SEA_LEVELS[0], kind, .../** @type {number[]} */ (place)]),
            ...cross(TILE_SIZES, SEA_LEVELS.slice(1), places.filter((_, index) => index % 3 === 0))
              .map(([size, seaLevel, place]) =>
                [size, seaLevel, 'town', .../** @type {number[]} */ (place)]),
          ].map((args) => [...args, chunkOf(/** @type {number} */ (args[3])),
            chunkOf(/** @type {number} */ (args[4]))]),
        ), {
          'there is no harbour': [100, (site) => site === null],
          'a village has a pier and no light': [40, (site, [, , kind]) =>
            site !== null && kind === 'str:village'],
          'a town has a light and a keeper': [40, (site) => site?.lighthouse && site.keeper],
          'a town has a pier and no dry ground for a light': [20, (site, [, , kind]) =>
            site !== null && kind === 'str:town' && site.lighthouse === null],
          'a light stands with no keeper': [1, (site) => site?.lighthouse && !site.keeper],
        }),
        gullTurn: table(gullTurn, [[0], [1], [2]]),
        gullShift: table(gullShift, cross(TIMES, [0, 1])),
        beamSweep: table(beamSweep, cross(LAMPS, [0, 2.5, 86400, -1])),
        figures: table(() => ({
          anglerAt: ANGLER_AT,
          anglerLook: ANGLER_LOOK,
          rod: ROD,
          lanternAt: PIER_LANTERN_AT,
          lanternSize: PIER_LANTERN_SIZE,
          gullPosts: GULL_POSTS,
          gullPerch: GULL_PERCH,
          keeperLook: KEEPER_LOOK,
          keeperTurn: KEEPER_TURN,
        }), [[]]),
      },
    }
  },
}
