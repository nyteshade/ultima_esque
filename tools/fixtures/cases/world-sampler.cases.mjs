// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { createSyntheticWorld, OBLONG_TILES } from '../synthetic-world.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn positions. */
const SEED_POSITIONS = 702

/** How many drawn positions each group adds to its fixed list. */
const DRAWN = 160

/** Drawn positions reach this many map widths either side of the map. */
const REACH_MAPS = 3

/**
 * Tile coordinates for one axis of the made-up world, which is 3 tiles and 12 vertices
 * wide with 4 vertices per tile (so one vertex is 0.25 of a tile):
 * on vertices (0, 0.25, 1), half way between two (0.125, 0.375, where `Math.round` meets
 * a tie), just inside the far edge (2.875, 2.9999), on the seam (3), past it (3.125, 6),
 * negative (-0.125, -3, -3.25), far away, and the values that are not finite.
 */
const TILE_COORDS = [
  0, -0, 0.125, 0.25, 0.375, 1, 1.6, 2.875, 2.9999, 3, 3.125, 6, -0.125, -0.375, -3,
  -3.25, 1e6 + 0.3, NaN, Infinity, -Infinity,
]

/** Seed for the drawn positions over the oblong world, and how many are drawn. */
const SEED_OBLONG = 704
const DRAWN_OBLONG = 60

/**
 * Tile coordinates for the oblong world, which is 5 tiles (20 vertices) across and 3
 * tiles (12 vertices) down: on vertices, between them, on the last vertex of each axis
 * (4.75 across, 2.75 down), between it and the far side, on the far side (5 and 3),
 * beyond both sides, and the values that are not finite.
 */
const OBLONG_COORDS = [
  0, 0.125, 1.6, 2.75, 2.875, 3, 3.125, 4.75, 4.875, 5, 5.5, 9, -0.125, -4, 1e6 + 0.3, NaN,
  Infinity, -Infinity,
]

/** Each way a map's two axes can wrap or stop, as `[x, y]`. */
const WRAPS = [[true, true], [true, false], [false, true], [false, false]]

/**
 * @param {import('../../../shared/world-loader.mjs').World} world - A made-up world.
 * @returns {unknown} Its grids and their sizes, encoded for the fixture.
 */
function gridsOf(world) {
  return encodeValue({
    vertexWidth: world.manifest.vertexWidth,
    vertexHeight: world.manifest.vertexHeight,
    verticesPerTile: world.manifest.verticesPerTile,
    heights: world.heights,
    blocked: world.blocked,
    speed: world.speed,
    materialIds: world.materialIds,
  })
}

/**
 * The four lookups over two small made-up worlds: a square one that wraps both ways, and
 * an oblong one asked with each axis wrapping and stopping in turn (the `oblong…` groups,
 * whose cases start with whether x wraps and whether y wraps). The whole of the real map
 * is covered by `sampler-whole-map.cases.mjs`; this one is committed and needs no world
 * file.
 *
 * @type {import('../fixture-source.mjs').FixtureSource}
 */
export default {
  module: 'shared/world-sampler.mjs',
  tracked: true,
  build() {
    const world = createSyntheticWorld()
    const sampler = createWorldSampler(world)
    const reach = REACH_MAPS * world.manifest.widthTiles
    const positions = [
      ...cross(TILE_COORDS, TILE_COORDS),
      ...seeded(SEED_POSITIONS, DRAWN, (random) =>
        [between(random, -reach, reach), between(random, -reach, reach)]),
    ]
    const oblong = createSyntheticWorld(OBLONG_TILES)
    const oblongPositions = [
      ...cross(OBLONG_COORDS, OBLONG_COORDS),
      ...seeded(SEED_OBLONG, DRAWN_OBLONG, (random) => [
        between(random, -REACH_MAPS * OBLONG_TILES.across, REACH_MAPS * OBLONG_TILES.across),
        between(random, -REACH_MAPS * OBLONG_TILES.down, REACH_MAPS * OBLONG_TILES.down),
      ]),
    ]
    const samplers = new Map(WRAPS.map(([x, y]) => [
      `${x},${y}`,
      createWorldSampler({ ...oblong, manifest: { ...oblong.manifest, wrap: { x, y } } }),
    ]))
    const oblongCases = cross(WRAPS, oblongPositions).map(([wrap, position]) =>
      [.../** @type {boolean[]} */ (wrap), .../** @type {number[]} */ (position)])
    const asked = (/** @type {keyof import('../../../shared/world-sampler.mjs').WorldSampler} */
      lookup) => (/** @type {boolean} */ wrapX, /** @type {boolean} */ wrapY,
      /** @type {number} */ tx, /** @type {number} */ ty) =>
      /** @type {import('../../../shared/world-sampler.mjs').WorldSampler} */ (
        samplers.get(`${wrapX},${wrapY}`))[lookup](tx, ty)

    return {
      world: gridsOf(world),
      oblong: gridsOf(oblong),
      groups: {
        heightAt: table(sampler.heightAt, positions),
        blockedAt: table(sampler.blockedAt, positions),
        speedClassAt: table(sampler.speedClassAt, positions),
        terrainAt: table(sampler.terrainAt, positions),
        oblongHeightAt: table(asked('heightAt'), oblongCases),
        oblongBlockedAt: table(asked('blockedAt'), oblongCases),
        oblongSpeedClassAt: table(asked('speedClassAt'), oblongCases),
        oblongTerrainAt: table(asked('terrainAt'), oblongCases),
      },
    }
  },
}
