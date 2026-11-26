// @ts-check

import * as THREE from 'three'
import { createGroundPalette, groundColor } from '../../../renderer/terrain/ground-color.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { createGroundWorld } from '../ground-world.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { TERRAIN_IDS } from '../rules-world.mjs'
import { table } from '../table.mjs'
import { catching } from '../thrown.mjs'

/** Seeds for the drawn inputs, one per group of cases. */
const SEED_ANYWHERE = 851
const SEED_SHORE = 852
const SEED_HIGH = 853

/** How many drawn cases each of those adds. */
const DRAWN_ANYWHERE = 700
const DRAWN_SHORE = 300
const DRAWN_HIGH = 200

/**
 * Heights tried at every sampled vertex, in meters above the sea: deep, the depth at
 * which the seabed is fully dark (14), shallow, either side of the foam line (-0.02) and
 * of the wet line (-0.05), the waterline, the beach (up to 0.4), meadow, hill, and above
 * the highest snow line (92 at the equator, 9 more where the patch noise is highest).
 */
const HEIGHTS = [-30, -14, -3, -0.05, -0.02, 0, 0.03, 0.2, 0.39, 5, 60, 120]

/**
 * Vertical parts of the surface normal tried: level, gentle, where rock starts to show
 * (1 - 0.14), where snow stops holding (0.4), steep and a cliff.
 */
const NORMALS = [1, 0.95, 0.86, 0.7, 0.4, 0.2]

/** Heights round the waterline that marsh vertices are also tried at, in meters. */
const SHORE_HEIGHTS = [-0.4, -0.02, 0.1, 0.3]

/** One marsh vertex in this many is tried at those heights. */
const MARSH_STRIDE = 4

/** Every this many vertices is tried at every height, so the sweep crosses all terrain. */
const VERTEX_STRIDE = 97

/** Each vertex stores its four strongest terrains. Mirrors `shared/world-loader.mjs`. */
const MATERIALS_PER_VERTEX = 4

/**
 * Inputs the rule is never given by the renderer but still answers: these stay on the
 * grid and vary only the two numbers.
 */
const ODD_NUMBERS = [[NaN, 1], [5, NaN], [Infinity, 1], [-Infinity, 0.5], [5, 2], [5, -1]]

/**
 * Vertices that are not on the grid, which the rule refuses: before the start, between
 * two vertices (a quarter of the way along, the bytes of four vertices line up as if they
 * were one), far past the end and not a number at all. The first vertex past the end and
 * the last one on the grid are added where the size of the grid is known.
 */
const OFF_THE_GRID = [
  -1, -4, 0.25, 96.5, 1e12, NaN, Infinity, -Infinity,
  // Numbers JavaScript writes its own way in the refusal: with an exponent from 1e21 up
  // and below 1e-6, and with every digit below that.
  1e21, -1.5e21, 1e-7, 2.5e-7, 123456789012345680000, 0.1 + 0.2,
]

/** A height and a slope to ask the vertices at the edges of the grid about. */
const EDGE_HEIGHT = 5
const EDGE_NORMAL = 0.95

/**
 * Sea levels the made-up country is also painted at, in tiles: its own is 0. The shore,
 * the seabed and the snow line go with the sea.
 */
const SEA_LEVELS = [0.3, -0.45, 2]

/** Heights above the sea tried at each of those sea levels, in meters. */
const ABOVE_THE_SEA = [-14, -0.5, -0.02, 0.03, 0.25, 0.5, 8, 104, 118]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/terrain/ground-color.js',
  tracked: true,
  build() {
    const world = createGroundWorld()
    const { manifest } = world
    const vertices = manifest.vertexWidth * manifest.vertexHeight
    const palette = createGroundPalette(manifest)
    const share = (/** @type {number} */ vertex, /** @type {string} */ id) => {
      let weight = 0

      for (let slot = 0; slot < MATERIALS_PER_VERTEX; slot++) {
        if (world.materialIds[vertex * MATERIALS_PER_VERTEX + slot] === TERRAIN_IDS.indexOf(id)) {
          weight += world.materialWeights[vertex * MATERIALS_PER_VERTEX + slot] / 255
        }
      }

      return weight
    }
    const rule = catching((
      /** @type {number} */ vertex, /** @type {number} */ height, /** @type {number} */ normalY,
    ) => {
      const color = new THREE.Color()
      const surface = [0, 0, 0, 0]

      groundColor(color, world, palette, vertex, height, normalY, surface)

      return { color: [color.r, color.g, color.b], surface }
    })
    const swept = []

    for (let vertex = 0; vertex < vertices; vertex += VERTEX_STRIDE) {
      for (const [index, height] of HEIGHTS.entries()) {
        swept.push([vertex, height, NORMALS[(vertex + index) % NORMALS.length]])
      }
    }

    // Marsh is rare in the made-up country and changes the shore, so every few marsh
    // vertices are also tried at the heights round the waterline.
    const marsh = Array.from({ length: vertices }, (_, vertex) => vertex)
      .filter((vertex) => share(vertex, 'swamp') > 0.5)
      .filter((_, index) => index % MARSH_STRIDE === 0)
      .flatMap((vertex, index) => SHORE_HEIGHTS.map((height) =>
        [vertex, height, NORMALS[index % NORMALS.length]]))
    const anyVertex = (/** @type {() => number} */ random) => Math.floor(random() * vertices)
    const rgb = (/** @type {THREE.Color} */ color) => [color.r, color.g, color.b]

    return {
      world: encodeValue({
        widthTiles: manifest.widthTiles,
        heightTiles: manifest.heightTiles,
        tileSizeMeters: manifest.tileSizeMeters,
        verticesPerTile: manifest.verticesPerTile,
        vertexWidth: manifest.vertexWidth,
        vertexHeight: manifest.vertexHeight,
        terrains: manifest.terrains,
        materialIds: world.materialIds,
        materialWeights: world.materialWeights,
      }),
      groups: {
        // The same rule with the sea elsewhere than at height 0, as
        // `[seaLevel, vertex, height, normalY]`.
        seaLevels: table(catching((
          /** @type {number} */ seaLevel, /** @type {number} */ vertex,
          /** @type {number} */ height, /** @type {number} */ normalY,
        ) => {
          const color = new THREE.Color()
          const surface = [0, 0, 0, 0]

          groundColor(
            color, { ...world, manifest: { ...manifest, seaLevel } }, palette, vertex, height,
            normalY, surface,
          )

          return { color: [color.r, color.g, color.b], surface }
        }), cross(SEA_LEVELS, [0, VERTEX_STRIDE, 1500, 4000], ABOVE_THE_SEA, [1, 0.7])
          .map(([seaLevel, vertex, above, normalY]) => [
            seaLevel, vertex,
            /** @type {number} */ (above)
            + /** @type {number} */ (seaLevel) * manifest.tileSizeMeters,
            normalY,
          ])),
        createGroundPalette: table(() => ({
          terrain: palette.terrain.map(rgb),
          surface: palette.surface,
          molten: palette.molten,
          road: palette.road,
          bog: palette.bog,
          farm: palette.farm,
          fallow: rgb(palette.fallow),
          mud: rgb(palette.mud),
          track: rgb(palette.track),
          sand: rgb(palette.sand),
          deep: rgb(palette.deep),
          rock: rgb(palette.rock),
          snow: rgb(palette.snow),
          dry: rgb(palette.dry),
          wet: rgb(palette.wet),
          foam: rgb(palette.foam),
        }), [[]]),
        groundColor: covering('groundColor', table(rule, [
          ...swept,
          ...marsh,
          ...ODD_NUMBERS.map(([height, normalY]) => [VERTEX_STRIDE, height, normalY]),
          ...[...OFF_THE_GRID, vertices, vertices + 1, -0, vertices - 1]
            .map((vertex) => [vertex, EDGE_HEIGHT, EDGE_NORMAL]),
          ...seeded(SEED_ANYWHERE, DRAWN_ANYWHERE, (random) =>
            [anyVertex(random), between(random, -20, 140), between(random, 0, 1)]),
          ...seeded(SEED_SHORE, DRAWN_SHORE, (random) =>
            [anyVertex(random), between(random, -0.5, 0.6), between(random, 0.5, 1)]),
          ...seeded(SEED_HIGH, DRAWN_HIGH, (random) =>
            [anyVertex(random), between(random, 20, 115), between(random, 0.1, 1)]),
        ]), {
          'the ground is under the sea': [200, (_, [, height]) => height < 0],
          'the ground is ploughed': [60, (_, [vertex, height]) =>
            height >= 0 && share(vertex, 'farmland') > 0.4],
          'a road is worn to a track': [20, (_, [vertex, height]) =>
            height >= 0 && share(vertex, 'road') > 0.82],
          'the ground is marsh': [40, (_, [vertex]) => share(vertex, 'swamp') > 0.5],
          'the rock glows with heat': [15, (ground) => ground.surface?.[3] > 0],
          'the ground is steep': [150, (_, [, height, normalY]) => height >= 0 && normalY < 0.6],
          'the ground is high enough for snow': [80, (_, [, height, normalY]) =>
            height > 101 && normalY > 0.4],
          'there are no materials to read': [10, (ground) => ground.throws === 'str:RangeError'],
        }),
      },
    }
  },
}
