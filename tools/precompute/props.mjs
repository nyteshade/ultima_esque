// @ts-check

import { bilinearWrapped } from '../../shared/grid.mjs'
import { smoothstep } from '../../shared/noise.mjs'
import { hashInts, mulberry32 } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { encodePropRecord } from '../../shared/prop-record.mjs'
import { BLOCKED_THRESHOLD } from './walk.mjs'

/**
 * Lists every prop model the catalog names, in a stable order. A model's ID in the world
 * file is its index in this list.
 *
 * @param {any} catalog - The parsed terrain catalog.
 * @returns {string[]} Model IDs.
 */
export function listPropModels(catalog) {
  const models = new Set()

  for (const terrain of Object.values(catalog.terrains)) {
    for (const prop of /** @type {any} */ (terrain).props ?? []) {
      for (const model of prop.models) {
        models.add(model)
      }
    }
  }

  return [...models]
}

/**
 * Scatters props over the map.
 *
 * Each tile draws from a generator seeded by `(seed, x mod size, y mod size, terrain,
 * prop kind)`, so output is the same on every run and matches across the wrap seam.
 * A candidate is kept with a probability that follows its terrain's local weight, which
 * thins props out toward the edge of their terrain, and how its stand thins it there
 * (`stands.mjs`): a forest's trees open into woodland at its edge and into clearings in
 * its body. Props stay above sea level unless
 * their catalog entry sets `minHeightTiles`, as reeds do to stand in the shallows, and
 * seabed props set `maxHeightTiles` to stay under it.
 *
 * @param {object} input
 * @param {import('./classify.mjs').Classified} input.classified - Per-tile terrain.
 * @param {any} input.catalog - The parsed terrain catalog.
 * @param {any} input.config - World config.
 * @param {import('./materials.mjs').TerrainWeights} input.weights - Terrain weights.
 * @param {Float32Array} input.heights - Vertex heights, in tiles.
 * @param {Uint8Array} input.blocked - Blocked value per vertex.
 * @param {(px: number, py: number) => boolean} input.cleared - True for a point, in
 *   tiles, on ground a site keeps clear of the world's props.
 * @param {{ x: number, y: number }[]} input.bridges - Bridge tiles.
 * @param {(stand: string | undefined, px: number, py: number) => number} input.stands -
 *   How much of a prop's density stands at a point (`stands.mjs`), 0–1.
 * @returns {{ chunks: Uint8Array[], chunksPerSide: number, models: string[],
 *   report: { terrain: string, kind: string, placed: number, per100m2: number,
 *   target: number[] }[] }} Encoded prop records per chunk, plus a density report.
 */
export function placeProps(input) {
  const {
    classified, catalog, config, weights, heights, blocked, cleared, bridges, stands,
  } = input
  const { size, terrainIds, tileCounts } = classified
  const vpt = config.verticesPerTile
  const n = size * vpt
  const chunkTiles = config.chunkTiles
  const chunksPerSide = size / chunkTiles
  const tileArea = config.tileSizeMeters * config.tileSizeMeters
  const seaLevel = catalog.seaLevel
  const models = listPropModels(catalog)
  /** @type {number[][]} */
  const records = Array.from({ length: chunksPerSide * chunksPerSide }, () => [])
  const bridgeKeys = new Set(bridges.map((bridge) => bridge.y * size + bridge.x))
  const report = []

  const slopeDegAt = (/** @type {number} */ px, /** @type {number} */ py) => {
    const step = 1 / vpt
    const hx = bilinearWrapped(heights, n, (px + step) * vpt, py * vpt)
      - bilinearWrapped(heights, n, (px - step) * vpt, py * vpt)
    const hy = bilinearWrapped(heights, n, px * vpt, (py + step) * vpt)
      - bilinearWrapped(heights, n, px * vpt, (py - step) * vpt)

    return Math.atan(Math.hypot(hx, hy) / (2 * step)) * 180 / Math.PI
  }

  const trodden = weights.vertexWeights[terrainIds.indexOf('road')]

  for (let t = 0; t < terrainIds.length; t++) {
    const share = weights.tileShares[t]
    const weight = weights.vertexWeights[t]
    const props = catalog.terrains[terrainIds[t]].props ?? []

    if (!share || !weight) {
      continue
    }

    props.forEach((/** @type {any} */ prop, /** @type {number} */ k) => {
      const [densityMin, densityMax] = prop.densityPer100m2
      const falloff = Math.min(0.5, Math.max(0.01, (prop.edgeFalloffTiles ?? 0.5) / 2))
      const modelIds = prop.models.map((/** @type {string} */ id) => models.indexOf(id))
      let placed = 0

      for (let y = 0; y < size; y++) {
        for (let x = 0; x < size; x++) {
          if (share[y * size + x] <= 0.02) {
            continue
          }

          const rng = mulberry32(hashInts(config.seed, x, y, t, k))
          const expected = (densityMin + (densityMax - densityMin) * rng()) * tileArea / 100
          const count = Math.floor(expected) + (rng() < expected - Math.floor(expected) ? 1 : 0)

          for (let c = 0; c < count; c++) {
            const px = x + rng()
            const py = y + rng()
            const model = modelIds[Math.floor(rng() * modelIds.length)]
            const rotation = rng()
            const scale = prop.scale[0] + (prop.scale[1] - prop.scale[0]) * rng()
            const tint = prop.tint[0] + (prop.tint[1] - prop.tint[0]) * rng()
            const chance = rng()
            const local = bilinearWrapped(weight, n, px * vpt, py * vpt)

            const kept = smoothstep(0.5 - falloff, 0.5 + falloff, local)
              * stands(prop.stand, px, py)

            if (chance >= kept) {
              continue
            }

            // Nothing grows in a road: feet and wheels keep it clear.
            if (trodden && bilinearWrapped(trodden, n, px * vpt, py * vpt) > 0.3) {
              continue
            }

            const floor = seaLevel + (prop.minHeightTiles ?? 0.02)

            const ground = bilinearWrapped(heights, n, px * vpt, py * vpt)

            if (ground < floor || ground > seaLevel + (prop.maxHeightTiles ?? Infinity)) {
              continue
            }

            if (!prop.allowBlocked
              && bilinearWrapped(blocked, n, px * vpt, py * vpt) >= BLOCKED_THRESHOLD) {
              continue
            }

            if (slopeDegAt(px, py) > (prop.maxSlopeDeg ?? 90)) {
              continue
            }

            const tileKey = wrapIndex(Math.floor(py), size) * size + wrapIndex(Math.floor(px), size)

            if (bridgeKeys.has(tileKey) || cleared(px, py)) {
              continue
            }

            const cx = Math.min(chunksPerSide - 1, Math.floor(px / chunkTiles))
            const cy = Math.min(chunksPerSide - 1, Math.floor(py / chunkTiles))

            encodePropRecord(records[cy * chunksPerSide + cx], {
              model,
              localX: (px - cx * chunkTiles) / chunkTiles,
              localZ: (py - cy * chunkTiles) / chunkTiles,
              rotation,
              scale,
              tint,
            })
            placed++
          }
        }
      }

      report.push({
        terrain: terrainIds[t],
        kind: prop.kind,
        placed,
        per100m2: placed / (tileCounts[t] * tileArea / 100),
        target: prop.densityPer100m2,
      })
    })
  }

  return {
    chunks: records.map((bytes) => Uint8Array.from(bytes)),
    chunksPerSide,
    models,
    report,
  }
}
