// @ts-check

import { gaussianBlurWrapped } from '../../shared/grid.mjs'
import { upsampleTileField } from './warp.mjs'

/**
 * @typedef {object} TerrainWeights
 * @property {(Float32Array | null)[]} tileShares - Blurred share of each terrain per tile.
 *   `null` for terrains the map doesn't use.
 * @property {(Float32Array | null)[]} vertexWeights - The same shares on the vertex grid.
 */

/**
 * Blurs a separate mask for each terrain type and upsamples it to the vertex grid.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile terrain.
 * @param {{ verticesPerTile: number, materialBlurTiles: number }} config - World config.
 * @param {import('./warp.mjs').Warp} warp - Shared sample offsets.
 * @returns {TerrainWeights} Per-terrain weights. They sum to 1 at every vertex.
 */
export function buildTerrainWeights(classified, config, warp) {
  const { size, terrainIds, terrainIndex, tileCounts } = classified
  /** @type {(Float32Array | null)[]} */
  const tileShares = []
  /** @type {(Float32Array | null)[]} */
  const vertexWeights = []

  for (let t = 0; t < terrainIds.length; t++) {
    if (tileCounts[t] === 0) {
      tileShares.push(null)
      vertexWeights.push(null)
      continue
    }

    const mask = new Float32Array(size * size)

    for (let i = 0; i < mask.length; i++) {
      mask[i] = terrainIndex[i] === t ? 1 : 0
    }

    const share = gaussianBlurWrapped(mask, size, config.materialBlurTiles)

    tileShares.push(share)
    vertexWeights.push(upsampleTileField(share, size, config.verticesPerTile, warp))
  }

  return { tileShares, vertexWeights }
}

/**
 * Keeps the 4 strongest terrain types at each vertex, normalized to sum to 255.
 *
 * @param {(Float32Array | null)[]} vertexWeights - Weight per terrain per vertex.
 * @param {number[]} priorities - Blend priority per terrain. Higher wins ties at edges.
 * @returns {{ ids: Uint8Array, weights: Uint8Array }} Four terrain indices and four
 *   weights per vertex, stored vertex after vertex.
 */
export function packTopFour(vertexWeights, priorities) {
  const used = vertexWeights
    .map((field, t) => ({ field, t, bias: 1 + 0.15 * priorities[t] }))
    .filter((entry) => entry.field !== null)
  const count = /** @type {Float32Array} */ (used[0].field).length
  const ids = new Uint8Array(count * 4)
  const weights = new Uint8Array(count * 4)
  const bestWeight = new Float64Array(4)
  const bestId = new Int32Array(4)

  for (let i = 0; i < count; i++) {
    bestWeight.fill(0)
    bestId.fill(-1)

    for (const { field, t, bias } of used) {
      let weight = /** @type {Float32Array} */ (field)[i] * bias
      let id = t

      if (weight <= 0) {
        continue
      }

      for (let slot = 0; slot < 4; slot++) {
        if (weight > bestWeight[slot]) {
          const swapWeight = bestWeight[slot]
          const swapId = bestId[slot]

          bestWeight[slot] = weight
          bestId[slot] = id
          weight = swapWeight
          id = swapId
        }
      }
    }

    const total = bestWeight[0] + bestWeight[1] + bestWeight[2] + bestWeight[3]
    let assigned = 0

    for (let slot = 0; slot < 4; slot++) {
      const quantized = Math.floor((bestWeight[slot] / total) * 255)

      ids[i * 4 + slot] = bestId[slot] < 0 ? bestId[0] : bestId[slot]
      weights[i * 4 + slot] = quantized
      assigned += quantized
    }

    weights[i * 4] += 255 - assigned
  }

  return { ids, weights }
}
