// @ts-check

import { gaussianBlurWrapped } from '../../shared/grid.mjs'
import { fbm } from '../../shared/noise.mjs'
import { upsampleTileField } from './warp.mjs'

/**
 * Looks up, blurs and clamps the base height of every tile.
 *
 * The clamp keeps water depths in order after the blur: each water type stays at or below
 * its `height.max` and each land type at or above its `height.min`.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile terrain.
 * @param {any} catalog - The parsed terrain catalog.
 * @param {{ blurRadiusTiles: number }} config - World config.
 * @returns {Float32Array} Height per tile center, in tiles above sea level.
 */
export function buildTileHeights(classified, catalog, config) {
  const { size, terrainIds, terrainIndex } = classified
  const specs = terrainIds.map((id) => catalog.terrains[id].height)
  const base = new Float32Array(size * size)

  for (let i = 0; i < base.length; i++) {
    base[i] = specs[terrainIndex[i]].base
  }

  const blurred = gaussianBlurWrapped(base, size, config.blurRadiusTiles / 2)

  for (let i = 0; i < blurred.length; i++) {
    const spec = specs[terrainIndex[i]]

    if (spec.min !== undefined && blurred[i] < spec.min) {
      blurred[i] = spec.min
    }

    if (spec.max !== undefined && blurred[i] > spec.max) {
      blurred[i] = spec.max
    }
  }

  return blurred
}

/**
 * Evaluates one terrain's surface noise.
 *
 * @param {string} style - `rolling`, `ridged`, `dunes` or `flat`.
 * @param {number} raw - Fractal noise in `[-1, 1]`.
 * @returns {number} Rolling: `[-1, 1]`. Ridged and dunes: `[0, 1]`. Flat: 0.
 */
function shapeNoise(style, raw) {
  if (style === 'ridged') {
    const ridge = 1 - Math.abs(raw)

    return ridge * ridge
  }

  if (style === 'dunes') {
    return Math.abs(raw)
  }

  return style === 'flat' ? 0 : raw
}

/**
 * Builds the vertex height field: upsampled base heights plus per-terrain surface detail.
 *
 * The detail noise repeats exactly once per map, so the wrap seam matches. Ridged detail
 * is scaled down toward the edge of its terrain, so mountains build up from foothills.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile terrain.
 * @param {any} catalog - The parsed terrain catalog.
 * @param {{ seed: number, verticesPerTile: number, blurRadiusTiles: number }} config
 * @param {import('./warp.mjs').Warp} warp - Shared sample offsets.
 * @param {(Float32Array | null)[]} vertexWeights - Weight per terrain per vertex.
 * @returns {Float32Array} Height per vertex, in tiles above sea level.
 */
export function buildHeightField(classified, catalog, config, warp, vertexWeights) {
  const { size, terrainIds } = classified
  const vpt = config.verticesPerTile
  const n = size * vpt
  const tileHeights = buildTileHeights(classified, catalog, config)
  const heights = gaussianBlurWrapped(upsampleTileField(tileHeights, size, vpt, warp), n, 1.2)

  const smooth = Float32Array.from(heights)

  for (let t = 0; t < terrainIds.length; t++) {
    const weights = vertexWeights[t]
    const spec = catalog.terrains[terrainIds[t]].height
    const noise = spec.noise
    const ridged = noise.style === 'ridged'
    const floor = spec.min ?? 0

    if (!weights || noise.amplitude === 0 || noise.style === 'flat') {
      continue
    }

    const cycles = Math.max(1, Math.round(size / noise.wavelengthTiles))
    const seed = config.seed + 500 + t * 37

    for (let vy = 0; vy < n; vy++) {
      for (let vx = 0; vx < n; vx++) {
        const i = vy * n + vx

        if (weights[i] > 0.001) {
          const raw = fbm(vx / n, vy / n, cycles, noise.octaves, seed)

          // Ridges stand tall only in the body of a range. A lone crag, whose smoothed
          // height has been pulled down by the low ground round it, stays a crag
          // instead of rising as a spire.
          const massif = ridged
            ? Math.min(1, Math.max(0.22, (smooth[i] - floor) / (spec.base - floor) * 1.25))
            : 1

          heights[i] += weights[i] * noise.amplitude * massif * shapeNoise(noise.style, raw)
        }
      }
    }
  }

  return heights
}
