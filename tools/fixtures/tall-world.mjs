// @ts-check

/** Tiles across and down: taller than wide, so a row wrapped by the width is the wrong row. */
const TILES_ACROSS = 8
const TILES_DOWN = 16

/** Side of one tile, in meters, and vertices along it. */
const TILE_SIZE_METERS = 10
const VERTICES_PER_TILE = 1

/** Each vertex stores its four strongest terrains. Mirrors `shared/world-loader.mjs`. */
const MATERIALS_PER_VERTEX = 4

/** A vertex's four weights sum to this: the largest byte. */
const WEIGHT_SUM = 255

/** Height of the whole of this flat world, in tiles above the sea. */
const HEIGHT = 1

/** The terrains: the north half of the map is the first and the south half the second. */
const TERRAINS = [{ id: 'desert', color: '#d8c59a' }, { id: 'grass', color: '#5f8a3c' }]

/**
 * Builds a small flat world that is taller than it is wide, whose north half is desert
 * and whose south half is grass. A rule that wraps a row by the map's width reads desert
 * in the south, so a fixture run over this world shows it.
 *
 * @returns {import('../../shared/world-loader.mjs').World} The made-up world.
 */
export function createTallWorld() {
  const vertexWidth = TILES_ACROSS * VERTICES_PER_TILE
  const vertexHeight = TILES_DOWN * VERTICES_PER_TILE
  const vertices = vertexWidth * vertexHeight
  const materialIds = new Uint8Array(vertices * MATERIALS_PER_VERTEX)
  const materialWeights = new Uint8Array(vertices * MATERIALS_PER_VERTEX)

  for (let vertex = 0; vertex < vertices; vertex++) {
    materialIds[vertex * MATERIALS_PER_VERTEX] = vertex < vertices / 2 ? 0 : 1
    materialWeights[vertex * MATERIALS_PER_VERTEX] = WEIGHT_SUM
  }

  return /** @type {any} */ ({
    manifest: {
      widthTiles: TILES_ACROSS,
      heightTiles: TILES_DOWN,
      tileSizeMeters: TILE_SIZE_METERS,
      verticesPerTile: VERTICES_PER_TILE,
      vertexWidth,
      vertexHeight,
      seaLevel: 0,
      wrap: { x: true, y: true },
      terrains: TERRAINS.map((terrain) => ({ ...terrain })),
      landmarks: [],
    },
    heights: new Float32Array(vertices).fill(HEIGHT),
    materialIds,
    materialWeights,
    blocked: new Uint8Array(vertices),
    speed: new Uint8Array(vertices),
    props: new ArrayBuffer(0),
  })
}
