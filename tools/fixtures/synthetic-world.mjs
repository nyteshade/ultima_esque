// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'

/** Seed for the made-up world's contents. */
const SEED = 701

/** Vertices per tile, the same as Meridian's so tile coordinates scale the same way. */
const VERTICES_PER_TILE = 4

/**
 * Tiles along each side. Three gives a grid 12 vertices wide: small enough to print in a
 * fixture, and not a power of two, so wrapping by bit mask would give wrong answers.
 */
const TILES = 3

/** Heights run from below sea level to mountain height, in tiles. */
const HEIGHT_LOW = -2
const HEIGHT_HIGH = 4

/** A byte holds 256 values. */
const BYTE_VALUES = 256

/** Meridian has five speed classes and twenty terrains; indices stay below these. */
const SPEED_CLASSES = 5
const TERRAINS = 20

/** Each vertex stores its four strongest terrains. Mirrors `shared/world-loader.mjs`. */
const MATERIALS_PER_VERTEX = 4

/**
 * Tiles across and down the oblong world: 20 vertices by 12, so that a lookup which took
 * the grid for square, or one axis for the other, would read the wrong vertex.
 */
export const OBLONG_TILES = Object.freeze({ across: 5, down: 3 })

/** Seed for the oblong world's contents. */
const OBLONG_SEED = 703

/**
 * Builds a tiny world with the same shape `loadWorld` returns, filled from a seeded
 * generator. The sampler fixture carries its grids, so a reader needs no world file.
 *
 * @param {{ across: number, down: number }} [tiles] - The map's size, in tiles. Left
 *   out, the world is three tiles each way.
 * @param {{ x: boolean, y: boolean }} [wrap] - Which axes repeat at the map's edges.
 *   Left out, both do.
 * @returns {import('../../shared/world-loader.mjs').World} The made-up world.
 */
export function createSyntheticWorld(
  tiles = { across: TILES, down: TILES }, wrap = { x: true, y: true },
) {
  const square = tiles.across === TILES && tiles.down === TILES
  const random = mulberry32(square ? SEED : OBLONG_SEED)
  const vertexWidth = tiles.across * VERTICES_PER_TILE
  const vertexHeight = tiles.down * VERTICES_PER_TILE
  const vertices = vertexWidth * vertexHeight
  const bytes = (/** @type {number} */ length, /** @type {number} */ values) =>
    Uint8Array.from({ length }, () => Math.floor(random() * values))

  return {
    manifest: {
      widthTiles: tiles.across,
      heightTiles: tiles.down,
      verticesPerTile: VERTICES_PER_TILE,
      vertexWidth,
      vertexHeight,
      wrap,
    },
    heights: Float32Array.from(
      { length: vertices },
      () => HEIGHT_LOW + random() * (HEIGHT_HIGH - HEIGHT_LOW),
    ),
    materialIds: bytes(vertices * MATERIALS_PER_VERTEX, TERRAINS),
    materialWeights: new Uint8Array(vertices * MATERIALS_PER_VERTEX),
    blocked: bytes(vertices, BYTE_VALUES),
    speed: bytes(vertices, SPEED_CLASSES),
    props: new ArrayBuffer(0),
  }
}
