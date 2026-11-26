// @ts-check

import * as THREE from 'three'
import { BLADE_HEIGHT } from '../../../renderer/grass/blade-clump-shape.js'
import {
  BUILDS_PER_FRAME, createGrassCells, FILL_MARGIN_CELLS, KEEP_MARGIN_CELLS, RADIUS,
} from '../../../renderer/grass/grass-cells.js'
import {
  BOUNDS_SHARE, CELL, COVER_KINDS, coverBounds, createGrassCover, FRESH, grassCell, GREEN_CROP,
  PETALS,
  RIPE_CROP, TALLEST,
} from '../../../renderer/grass/grass-cover.js'
import {
  bladeBend, FADE_FROM, grassFade, grassGust, grassPush, grassSway, grassTread,
  GUST_IN_STILL_AIR, GUST_PER_WIND, GUST_REACH, QUICK_GUST, SLOW_GUST, SLOW_GUST_SHARE,
  TREAD_EDGE, TREAD_PRESS, TREAD_PUSH, WIND_LEAN,
} from '../../../renderer/grass/grass-sway.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { createGroundWorld } from '../ground-world.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'
import { createTallWorld } from '../tall-world.mjs'
import { catching } from '../thrown.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_SWAY = 1141
const SEED_WALK = 1142

/** How many drawn cases each group of the sway adds. */
const DRAWN = 120

/**
 * Of a cell's clumps, the ones written out in full: every one of this many for each
 * kind of ground cover, in the order of `COVER_KINDS`. Flowers are few, and every one is
 * written; the sums the `scatter` group keeps hold every clump of every kind.
 */
const WRITTEN_EVERY = [16, 1, 24]

/**
 * Cells that are not plain cells of the map: off each edge, whole maps away, between two
 * cells, at the limits of 32-bit integers where the hash wraps, and too far to count.
 */
const ODD_CELLS = [
  [-1, -1], [30, 30], [-31, 61], [1000003, -1000000], [0.5, 2.5], [-0, 0], [2 ** 31, 5],
  [2 ** 32 + 1, 3], [-(2 ** 31) - 1, 7], [1e17, 4],
]

/** Cells that are nowhere, which the rule refuses. */
const NOWHERE = [[NaN, 0], [0, NaN], [Infinity, 3], [3, -Infinity]]

/** Cells whose clumps are written out, across the map: one in this many columns and rows. */
const WRITTEN_STRIDE = 4

/**
 * Sides of a tile, in meters, that the made-up ground is also tried with, and one cell in
 * how many is tried.
 */
const TILE_SIZES = [12, 14, 7.5, 9.5]
const TILE_SIZE_STRIDE = 3

/**
 * Sea levels the made-up country is also grown at, in tiles: its own is 0. A higher sea
 * bares the low ground and a lower one lets grass down onto what was beach.
 */
const SEA_LEVELS = [0.2, -0.2]

/**
 * Sizes of a cell, as its width and depth in meters: the wanted one, ones fitted to maps
 * it does not divide, and sizes that are none.
 */
const CELL_SIZES = [[8, 8], [7.5, 8], [8.064516129032258, 7.826086956521739], [0, 8], [NaN, 8]]

/**
 * Maps, as `[widthTiles, heightTiles, tileSizeMeters]`: Meridian, the made-up worlds, ones
 * the wanted cell does not divide, one smaller than a cell, and ones of no size.
 */
const MAPS = [
  [512, 512, 10], [24, 24, 10], [8, 16, 10], [8, 16, 7.5], [24, 24, 9.5], [25, 31, 10],
  [1, 1, 3], [1, 1, 4], [1, 1, 12], [0, 8, 10], [8, 8, 0], [8, 8, NaN], [8, 8, Infinity],
  [3, 7, 1.1], [1000, 333, 2.5],
]

/** Heights of a cell's lowest root and tallest reach, in meters, for its bounds. */
const BOUNDS = [
  [0.35, 1.85], [2, 9.5], [-3, 40], [5, 5], [0, 0], [Infinity, -Infinity], [NaN, 1], [7, 6.5],
]

/** Distances from the focus, in meters, round each line the fade and the tread draw. */
const DISTANCES = [
  0, -0, 0.1, 0.2, 0.2000001, 0.45, 0.7, 0.7000001, 5, RADIUS * FADE_FROM, 35.2000001, 50,
  63.999, RADIUS, 64.001, 1e6, NaN, Infinity, -3,
]

/**
 * @param {number} from - First whole number.
 * @param {number} count - How many.
 * @returns {number[]} That many whole numbers from the first.
 */
const span = (from, count) => Array.from({ length: count }, (_, index) => from + index)

/**
 * Moves the focus about and records which cells are thrown away and which are filled.
 *
 * @param {import('../../../renderer/grass/grass-cover.js').GrassCell} cell - The size of
 *   one cell, in meters.
 * @returns {{ args: unknown[], result: unknown }} Each frame's focus, in meters, with the
 *   cell's width and depth, and for
 *   each frame the cells dropped and built as `[column, row]` and how many are kept.
 */
function walk(cell) {
  const random = seeded(SEED_WALK, 400, (draw) => [draw()]).flat()
  const cells = createGrassCells(cell)
  /** @type {number[][]} */
  const steps = []
  let [x, z] = [3.5, -5.25]
  const stay = (/** @type {number} */ frames) => {
    for (let frame = 0; frame < frames; frame++) {
      steps.push([x, z])
    }
  }

  // Stand until every cell in reach is filled, then stand on with nothing to do.
  stay(40)

  // Walk, run and fly, turning now and then, across the start of the map and back.
  for (let frame = 0; frame < 150; frame++) {
    const pace = [0.07, 0.3, 2.5][Math.floor(/** @type {number} */ (random[frame]) * 3)]
    const way = /** @type {number} */ (random[150 + frame]) * 6.283

    x += Math.sin(way) * pace * 3 - 0.9
    z += Math.cos(way) * pace * 3 + 0.4
    steps.push([x, z])
  }

  // Put down far away, then at each edge of a cell, then nowhere, then too far to count.
  for (const [nx, nz] of [
    [5000.5, -7200.25], [8, 16], [7.999999, 15.999999], [-0, -0], [-0.000001, 0],
    [NaN, 0], [0, Infinity], [-Infinity, NaN], [1e17, -1e17], [0, 0],
  ]) {
    [x, z] = [nx, nz]
    stay(4)
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([steps, [cell.width, cell.depth]])),
    result: encodeValue(steps.map(([fx, fz]) => {
      const { dropped, built } = cells.step(fx, fz)

      return {
        dropped: dropped.map((cell) => [cell.ix, cell.iz]),
        built: built.map((cell) => [cell.ix, cell.iz]),
        kept: cells.count(),
      }
    })),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/grass/grass-cover.js',
  tracked: true,
  build() {
    const world = createGroundWorld()
    const { manifest } = world
    const cover = createGrassCover(world, createWorldSampler(world), (hex) => new THREE.Color(hex))
    const cellsAcross = manifest.widthTiles * manifest.tileSizeMeters / CELL
    const kinds = span(0, COVER_KINDS.length)
    const everyCell = cross(kinds, span(0, cellsAcross), span(0, cellsAcross))
    const written = [
      ...cross(kinds, span(0, cellsAcross), span(0, cellsAcross))
        .filter(([, ix, iz]) => /** @type {number} */ (ix) % WRITTEN_STRIDE === 2
          && /** @type {number} */ (iz) % WRITTEN_STRIDE === 3),
      ...cross(kinds, ODD_CELLS).map(([kind, cell]) => [kind, .../** @type {number[]} */ (cell)]),
    ]
    // What grows in a cell, in short: how many clumps, the lowest root and the tallest
    // reach, and each of a clump's five exact numbers added up over the cell in order.
    const tall = createTallWorld()
    const tallCover = createGrassCover(
      tall, createWorldSampler(tall), (hex) => new THREE.Color(hex),
    )
    const shortly = (/** @type {typeof cover} */ of) => catching((/** @type {number} */ kind,
      /** @type {number} */ ix, /** @type {number} */ iz) => {
      const grown = of(kind, ix, iz)

      if (!grown) {
        return null
      }

      const sums = [0, 0, 0, 0, 0]

      for (let clump = 0; clump < grown.shapes.length / 2; clump++) {
        sums[0] += grown.offsets[clump * 3]
        sums[1] += grown.offsets[clump * 3 + 1]
        sums[2] += grown.offsets[clump * 3 + 2]
        sums[3] += grown.shapes[clump * 2]
        sums[4] += grown.shapes[clump * 2 + 1]
      }

      return { count: grown.shapes.length / 2, low: grown.low, high: grown.high, sums }
    })
    const scatter = shortly(cover)
    const some = (/** @type {number} */ kind, /** @type {number[]} */ values,
      /** @type {number} */ each) => {
      const out = []

      for (let clump = 0; clump * each < values.length; clump += WRITTEN_EVERY[kind]) {
        out.push(values.slice(clump * each, clump * each + each))
      }

      return out
    }
    const clumps = (/** @type {number} */ kind, /** @type {number} */ ix,
      /** @type {number} */ iz) => {
      const grown = cover(kind, ix, iz)

      return grown && { roots: some(kind, grown.offsets, 3), shapes: some(kind, grown.shapes, 2) }
    }
    const tints = (/** @type {number} */ kind, /** @type {number} */ ix,
      /** @type {number} */ iz) => {
      const grown = cover(kind, ix, iz)

      return grown && some(kind, grown.tints, 3)
    }
    const grows = (/** @type {number} */ kind) => (/** @type {any} */ grown, /** @type {any[]} */
      [of]) => grown !== null && of === kind

    return {
      world: encodeValue({
        terrains: manifest.terrains,
        materialIds: world.materialIds,
        materialWeights: world.materialWeights,
      }),
      // A world taller than it is wide, whole: its grids are small.
      tall: encodeValue({
        widthTiles: tall.manifest.widthTiles,
        heightTiles: tall.manifest.heightTiles,
        tileSizeMeters: tall.manifest.tileSizeMeters,
        verticesPerTile: tall.manifest.verticesPerTile,
        vertexWidth: tall.manifest.vertexWidth,
        vertexHeight: tall.manifest.vertexHeight,
        terrains: tall.manifest.terrains,
        heights: tall.heights,
        blocked: tall.blocked,
        speed: tall.speed,
        materialIds: tall.materialIds,
        materialWeights: tall.materialWeights,
      }),
      constants: encodeValue({
        CELL, RADIUS, BUILDS_PER_FRAME, FILL_MARGIN_CELLS, KEEP_MARGIN_CELLS, TALLEST,
        BOUNDS_SHARE, FRESH, RIPE_CROP, GREEN_CROP, PETALS,
        kinds: COVER_KINDS.map(({ name, density, salt, scale }) =>
          ({ name, density, salt, scale })),
        BLADE_HEIGHT, FADE_FROM, QUICK_GUST, SLOW_GUST, SLOW_GUST_SHARE, GUST_REACH, GUST_PER_WIND,
        GUST_IN_STILL_AIR, WIND_LEAN, TREAD_EDGE, TREAD_PUSH, TREAD_PRESS,
        WRITTEN_EVERY,
      }),
      groups: {
        scatter: covering('scatter', table(scatter, [
          ...everyCell,
          ...cross(kinds, ODD_CELLS).map(([kind, cell]) =>
            [kind, .../** @type {number[]} */ (cell)]),
          ...cross(kinds, NOWHERE).map(([kind, cell]) => [kind, .../** @type {number[]} */ (cell)]),
        ]), {
          'grass grows': [300, grows(0)],
          'flowers grow': [150, grows(1)],
          'a crop stands': [40, grows(2)],
          'nothing of the kind grows': [600, (grown) => grown === null],
          'the cell is nowhere': [12, (grown) => grown?.throws === 'str:RangeError'],
          'most clumps tried grow': [5, (grown, [kind]) => kind === 0 && grown?.count > 144],
          'a few clumps grow': [50, (grown) => grown?.count > 0 && grown?.count < 10],
        }),
        // Grass over every cell of the tall world: none in its desert north, and in its
        // south only if a row is wrapped by the map's height and not by its width.
        tallWorld: covering('tallWorld', table(shortly(tallCover), cross(
          [0], span(-1, tall.manifest.widthTiles * tall.manifest.tileSizeMeters / CELL + 2),
          span(-1, tall.manifest.heightTiles * tall.manifest.tileSizeMeters / CELL + 2),
        )), {
          'grass grows in the south': [100, (grown, [, , iz]) => grown !== null && iz >= 10],
          'nothing grows in the north': [80, (grown, [, , iz]) => grown === null && iz < 9],
        }),
        // Grass over the same ground with larger tiles, which makes every slope steeper
        // in meters: more of it is too steep to grow on, and more clumps stand near the
        // line.
        tileSizes: table(
          (tileSizeMeters, ix, iz) => shortly(createGrassCover(
            { ...world, manifest: { ...manifest, tileSizeMeters } },
            createWorldSampler(world),
            (hex) => new THREE.Color(hex),
          ))(0, ix, iz),
          TILE_SIZES.flatMap((size) => {
            // Cells across the map, of the size fitted to it: a whole number.
            const across = Math.round(manifest.widthTiles * size
              / grassCell({ ...manifest, tileSizeMeters: size }).width)

            return cross([size], span(0, across), span(0, across))
              .filter(([, ix, iz]) => (/** @type {number} */ (ix) + /** @type {number} */ (iz))
                % TILE_SIZE_STRIDE === 0)
          }),
        ),
        // Grass over the same ground with the sea higher and lower: the bare beach is
        // measured from the world's sea level, not from height 0.
        seaLevels: table(
          (seaLevel, ix, iz) => shortly(createGrassCover(
            { ...world, manifest: { ...manifest, seaLevel } },
            createWorldSampler(world),
            (hex) => new THREE.Color(hex),
          ))(0, ix, iz),
          cross(SEA_LEVELS, span(0, cellsAcross), span(0, cellsAcross))
            .filter(([, ix, iz]) => (/** @type {number} */ (ix) + /** @type {number} */ (iz))
              % TILE_SIZE_STRIDE === 0),
        ),
        clumps: covering('clumps', table(clumps, written), {
          'grass is written out': [8, grows(0)],
          'flowers are written out': [6, grows(1)],
          'a crop is written out': [2, grows(2)],
          'a green crop stands half as tall': [1, (grown, [kind]) => kind === 2
            && grown?.shapes.some((/** @type {number[]} */ shape) => shape[1] < 1.1)],
          'ripe grain stands tall': [1, (grown, [kind]) => kind === 2
            && grown?.shapes.some((/** @type {number[]} */ shape) => shape[1] >= 1.7)],
        }),
        tints: table(tints, written),
        coverBounds: table(
          (low, high, width, depth) => coverBounds(low, high, { width, depth }),
          cross(BOUNDS, CELL_SIZES).map(([bounds, cell]) =>
            [.../** @type {number[]} */ (bounds), .../** @type {number[]} */ (cell)]),
        ),
        grassCell: table(
          (widthTiles, heightTiles, tileSizeMeters) =>
            Object.values(grassCell({ widthTiles, heightTiles, tileSizeMeters })),
          MAPS,
        ),
        // The wanted cell, as on a map it divides, and an oblong one fitted to a map it
        // does not: more columns are kept than rows.
        cells: [walk({ width: CELL, depth: CELL }), walk({ width: 7.5, depth: 8.25 })],
        grassFade: table(grassFade, [
          ...DISTANCES.map((distance) => [RADIUS, distance]),
          ...cross([0, 1, 30.5, NaN], [0, 0.5, 1, 20, 31]),
          ...seeded(SEED_SWAY, DRAWN, (random) => [RADIUS, between(random, 30, 70)]),
        ]),
        bladeBend: table(bladeBend, [
          ...cross([0, -0, 0.1, 0.3025, BLADE_HEIGHT, 0.6, NaN], [0.55, 1, 1.45, 2.05], [0, 0.5]),
          ...seeded(SEED_SWAY + 1, DRAWN, (random) =>
            [between(random, 0, BLADE_HEIGHT), between(random, 0.55, 2.05), random()]),
        ]),
        grassGust: table(grassGust, [
          ...cross([0, 0.5, 60, 86400, NaN], [0, -0, 1234.5, -5119.75], [0, 77.25, -2048]),
          ...seeded(SEED_SWAY + 2, DRAWN, (random) =>
            [between(random, 0, 3600), between(random, -5200, 5200), between(random, -5200, 5200)]),
        ]),
        grassSway: table(grassSway, [
          ...cross([-1.6, -0.3, 0, 1, 1.6, NaN], [0, 0.4, 1, 2.05], [0, 0.2, 1, 1.5]),
          ...seeded(SEED_SWAY + 3, DRAWN, (random) =>
            [between(random, -1.6, 1.6), between(random, 0, 2.05), random()]),
        ]),
        grassTread: table(grassTread, [
          ...cross(DISTANCES, [0, 0.4, 2.05], [0, 1]),
          ...seeded(SEED_SWAY + 4, DRAWN, (random) =>
            [between(random, 0, 1), between(random, 0, 2.05), 1]),
        ]),
        grassPush: table(grassPush, [
          ...cross([0, -0, 0.3, -0.4, 3, NaN, Infinity], [0, -0, 0.4, -0.2, -4], [0, 0.35, 2.05]),
          ...seeded(SEED_SWAY + 5, DRAWN, (random) =>
            [between(random, -0.8, 0.8), between(random, -0.8, 0.8), between(random, 0, 2.05)]),
        ]),
      },
    }
  },
}
