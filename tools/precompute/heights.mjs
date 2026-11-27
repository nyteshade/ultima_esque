// @ts-check

import { gaussianBlurWrapped } from '../../shared/grid.mjs'
import { fbm } from '../../shared/noise.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { reliefField } from '../relief/relief.mjs'
import { channelHeights, cutChannel, riverAbove } from './channels.mjs'
import { upsampleTileField } from './warp.mjs'

/** The terrain a river is bridged by: part of the river's channel, at its own height. */
const BRIDGE = 'bridge'

/**
 * Looks up, blurs and clamps the base height of every tile.
 *
 * Three rules shape the base before the blur. A river's channel deepens from a brook's
 * at its source to the full river's with the length of river above it
 * (`channels.mjs`). Ground that follows the land round it, a road, takes the mean base
 * of the tiles about it that do not, so a road on the hills is not sunk to the plain's
 * height. And the upland is raised by its relief (`tools/relief/relief.mjs`): by how far
 * into the hills a tile lies.
 *
 * The clamp keeps water depths in order after the blur: each water type stays at or below
 * its `height.max` and each land type at or above its `height.min`, the relief added.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile terrain.
 * @param {any} catalog - The parsed terrain catalog.
 * @param {{ blurRadiusTiles: number }} config - World config.
 * @returns {Float32Array} Height per tile center, in tiles above sea level.
 */
export function buildTileHeights(classified, catalog, config) {
  const { size, terrainIds, terrainIndex } = classified
  const specs = terrainIds.map((id) => catalog.terrains[id].height)
  const channel = specs.map((spec) => spec.channel === true)
  const above = riverAbove(classified, (t) => channel[t] || terrainIds[t] === BRIDGE)
  const follows = (/** @type {number} */ i) => specs[terrainIndex[i]].relief === 'follows'
  const relief = reliefField(
    (i) => specs[terrainIndex[i]].relief === 'upland',
    follows,
    size,
  )
  const base = new Float32Array(size * size)
  const max = new Float32Array(size * size)

  for (let i = 0; i < base.length; i++) {
    const spec = specs[terrainIndex[i]]
    const own = channel[terrainIndex[i]] ? channelHeights(spec, above[i]) : null

    base[i] = own ? own.base : spec.base
    max[i] = own ? own.max : (spec.max ?? Infinity)
  }

  // Each tile's own base before any relief is added: a road takes the mean of its
  // neighbours' bases from here, so the relief is added to it once, its own, and not
  // again with the relief of the neighbours the loop below has already raised.
  const own = Float32Array.from(base)

  for (let i = 0; i < base.length; i++) {
    if (follows(i)) {
      const x = i % size
      const y = (i - x) / size
      let sum = 0
      let count = 0

      for (let dy = -1; dy <= 1; dy++) {
        for (let dx = -1; dx <= 1; dx++) {
          const j = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)

          if (!follows(j)) {
            sum += own[j]
            count++
          }
        }
      }

      base[i] = count > 0 ? Math.max(sum / count, specs[terrainIndex[i]].min ?? -Infinity) : base[i]
    }

    base[i] += relief[i]
  }

  const blurred = gaussianBlurWrapped(base, size, config.blurRadiusTiles / 2)

  for (let i = 0; i < blurred.length; i++) {
    const spec = specs[terrainIndex[i]]

    if (spec.min !== undefined && blurred[i] < spec.min + relief[i]) {
      blurred[i] = spec.min + relief[i]
    }

    if (blurred[i] > max[i]) {
      blurred[i] = max[i]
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
 * @param {number} seaLevel - The sea's height, in tiles: a river's bed is cut below it.
 * @returns {Float32Array} Height per vertex, in tiles above sea level.
 */
export function buildHeightField(classified, catalog, config, warp, vertexWeights, seaLevel) {
  const { size, terrainIds } = classified
  const vpt = config.verticesPerTile
  const n = size * vpt
  const tileHeights = buildTileHeights(classified, catalog, config)
  const heights = gaussianBlurWrapped(upsampleTileField(tileHeights, size, vpt, warp), n, 1.2)

  const smooth = Float32Array.from(heights)
  // The ground's roughness is not laid over a river's channel, so the hills' bumps do not
  // fill a brook running down between them.
  const channels = terrainIds
    .map((id, t) => (catalog.terrains[id].height.channel || id === BRIDGE
      ? vertexWeights[t]
      : null))
    .filter((weights) => weights !== null)
  const channelShare = (/** @type {number} */ i) =>
    Math.min(1, channels.reduce(
      (sum, weights) => sum + /** @type {Float32Array} */ (weights)[i], 0,
    ))
  const open = (/** @type {number} */ i) => 1 - channelShare(i)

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
            * open(i)
        }
      }
    }
  }

  for (let i = 0; i < heights.length; i++) {
    heights[i] = cutChannel(heights[i], channelShare(i), seaLevel)
  }

  return heights
}
