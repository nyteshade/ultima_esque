// @ts-check

import { bilinearWrapped } from '../../shared/grid.mjs'
import { fbm, smoothstep } from '../../shared/noise.mjs'

/**
 * @typedef {object} Warp
 * @property {Float32Array} dx - Sample offset along x for every vertex, in tiles.
 * @property {Float32Array} dy - Sample offset along y for every vertex, in tiles.
 */

/**
 * Builds the sample offsets that bend tile edges so the grid doesn't show.
 *
 * Every tile-to-vertex upsample uses the same offsets, so heights, ground materials and
 * walkability bend together. The offset is zero at tile centers, which keeps each tile's
 * center value exact, and strongest along tile edges, where terrain boundaries sit.
 *
 * @param {number} size - Map width and height, in tiles.
 * @param {number} vpt - Vertices per tile edge.
 * @param {{ seed: number, warp: { amplitudeTiles: number, wavelengthTiles: number } }} config
 * @returns {Warp} Offsets on the vertex grid.
 */
export function buildWarp(size, vpt, config) {
  const n = size * vpt
  const dx = new Float32Array(n * n)
  const dy = new Float32Array(n * n)
  const cycles = Math.max(1, Math.round(size / config.warp.wavelengthTiles))
  const amplitude = config.warp.amplitudeTiles

  for (let vy = 0; vy < n; vy++) {
    for (let vx = 0; vx < n; vx++) {
      const tx = vx / vpt
      const ty = vy / vpt
      const fx = Math.abs(tx - Math.floor(tx) - 0.5)
      const fy = Math.abs(ty - Math.floor(ty) - 0.5)
      const edge = smoothstep(0, 0.5, Math.max(fx, fy))

      if (edge > 0) {
        const u = tx / size
        const v = ty / size
        const i = vy * n + vx

        dx[i] = amplitude * edge * fbm(u, v, cycles, 3, config.seed + 11)
        dy[i] = amplitude * edge * fbm(u, v, cycles, 3, config.seed + 23)
      }
    }
  }

  return { dx, dy }
}

/**
 * Upsamples a per-tile field to the vertex grid, bending samples by the shared warp.
 *
 * @param {ArrayLike<number>} field - Row-major value per tile, taken at tile centers.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} vpt - Vertices per tile edge.
 * @param {Warp} warp - Shared sample offsets.
 * @returns {Float32Array} Row-major value per vertex.
 */
export function upsampleTileField(field, size, vpt, warp) {
  const n = size * vpt
  const out = new Float32Array(n * n)

  for (let vy = 0; vy < n; vy++) {
    for (let vx = 0; vx < n; vx++) {
      const i = vy * n + vx

      out[i] = bilinearWrapped(
        field,
        size,
        vx / vpt + warp.dx[i] - 0.5,
        vy / vpt + warp.dy[i] - 0.5,
      )
    }
  }

  return out
}
