// @ts-check

import { readFile } from 'node:fs/promises'
import path from 'node:path'
import { classifyGrid, WALK_CLASSES } from './classify.mjs'
import { loadMapGrid } from './decode.mjs'
import { buildHeightField } from './heights.mjs'
import { buildBridges, buildLandmarks } from './landmarks.mjs'
import { buildTerrainWeights, packTopFour } from './materials.mjs'
import { placeProps } from './props.mjs'
import { buildWalkability } from './walk.mjs'
import { buildWarp } from './warp.mjs'
import { sha256 } from './writer.mjs'

/**
 * @typedef {object} BuiltWorld
 * @property {any} manifest - Manifest fields known before the binaries are written.
 * @property {Float32Array} heights - Height per vertex, in tiles.
 * @property {Uint8Array} materialIds - Four terrain indices per vertex.
 * @property {Uint8Array} materialWeights - Four weights per vertex.
 * @property {Uint8Array} blocked - Blocked value per vertex.
 * @property {Uint8Array} speed - Speed class per vertex.
 * @property {Uint8Array[]} propChunks - Encoded prop records per chunk.
 * @property {number} chunksPerSide - Chunks along one side of the map.
 * @property {any} config - The world config that was used.
 * @property {import('./classify.mjs').Classified} classified - Per-tile data, for tests.
 * @property {any[]} propReport - Prop density per terrain and kind.
 */

/**
 * Runs the whole precompute step in memory.
 *
 * Only this step reads the tile table and the terrain catalog. Its output is everything
 * the renderer needs, with no game tile numbers left in it.
 *
 * @param {string} configPath - World config path, relative to `root`.
 * @param {string} root - Project root.
 * @returns {Promise<BuiltWorld>} The built world.
 */
export async function buildWorld(configPath, root) {
  const configRaw = await readFile(path.join(root, configPath))
  const config = JSON.parse(configRaw.toString('utf8'))
  const tileTableRaw = await readFile(path.join(root, config.tileTable))
  const catalogRaw = await readFile(path.join(root, config.catalog))
  const tileTable = JSON.parse(tileTableRaw.toString('utf8'))
  const catalog = JSON.parse(catalogRaw.toString('utf8'))
  const { grid, size, map, data, raw } = await loadMapGrid(tileTable, config.map, root)

  if (size % config.chunkTiles !== 0) {
    throw new Error(`Map size ${size} is not a multiple of chunkTiles ${config.chunkTiles}`)
  }

  const classified = classifyGrid(grid, size, tileTable, catalog)
  const warp = buildWarp(size, config.verticesPerTile, config)
  const weights = buildTerrainWeights(classified, config, warp)
  const heights = buildHeightField(classified, catalog, config, warp, weights.vertexWeights)
  const walk = buildWalkability(classified, config, warp)
  const landmarks = buildLandmarks(classified, data, catalog, config, heights)
  const bridges = buildBridges(classified, config, heights)
  const terrains = classified.terrainIds.map((id) => catalog.terrains[id])
  const packed = packTopFour(
    weights.vertexWeights,
    terrains.map((terrain) => terrain.ground.blendPriority),
  )
  const props = placeProps({
    classified,
    catalog,
    config,
    weights,
    heights,
    blocked: walk.blocked,
    landmarks,
    bridges,
  })

  return {
    manifest: {
      format: 'overland-world',
      version: 1,
      game: config.game,
      map: config.map,
      widthTiles: size,
      heightTiles: size,
      tileSizeMeters: config.tileSizeMeters,
      verticesPerTile: config.verticesPerTile,
      vertexWidth: size * config.verticesPerTile,
      vertexHeight: size * config.verticesPerTile,
      seaLevel: map.seaLevel ?? catalog.seaLevel,
      wrap: map.wrap,
      chunkTiles: config.chunkTiles,
      terrains: classified.terrainIds.map((id, index) => ({
        id,
        material: terrains[index].ground.material,
        color: terrains[index].ground.color,
        ...(terrains[index].water ? { water: terrains[index].water } : {}),
      })),
      speedClasses: WALK_CLASSES.map((id) => config.speedClasses.find(
        (/** @type {any} */ entry) => entry.id === id,
      )),
      models: props.models,
      landmarks,
      bridges,
      inputs: {
        mapSha256: sha256(raw),
        tileTableSha256: sha256(tileTableRaw),
        catalogSha256: sha256(catalogRaw),
        configSha256: sha256(configRaw),
        source: map.source,
      },
    },
    heights,
    materialIds: packed.ids,
    materialWeights: packed.weights,
    blocked: walk.blocked,
    speed: walk.speed,
    propChunks: props.chunks,
    chunksPerSide: props.chunksPerSide,
    config,
    classified,
    propReport: props.report,
  }
}
