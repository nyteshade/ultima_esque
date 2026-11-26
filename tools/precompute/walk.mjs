// @ts-check

import { gaussianBlurWrapped } from '../../shared/grid.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'
import { BLOCKED } from './classify.mjs'
import { upsampleTileField } from './warp.mjs'

/** Stored blocked value that marks the walkable boundary (0.5). */
export const BLOCKED_THRESHOLD = 128

/**
 * Builds the per-vertex walkability data.
 *
 * The blocked value is a blurred mask of blocked tiles, so the boundary is a smooth curve
 * an avatar can slide along. A stored value of 128 or more is blocked.
 *
 * @param {import('./classify.mjs').Classified} classified - Per-tile walk classes.
 * @param {{ verticesPerTile: number, walkBlurTiles: number }} config - World config.
 * @param {import('./warp.mjs').Warp} warp - Shared sample offsets.
 * @returns {{ blocked: Uint8Array, speed: Uint8Array }} Blocked value (0–255) and speed
 *   class index per vertex.
 */
export function buildWalkability(classified, config, warp) {
  const { size, walkClass } = classified
  const vpt = config.verticesPerTile
  const n = size * vpt
  const mask = new Float32Array(size * size)

  for (let i = 0; i < mask.length; i++) {
    mask[i] = walkClass[i] === BLOCKED ? 1 : 0
  }

  const field = upsampleTileField(
    gaussianBlurWrapped(mask, size, config.walkBlurTiles),
    size,
    vpt,
    warp,
  )
  const blocked = new Uint8Array(n * n)
  const speed = new Uint8Array(n * n)

  for (let vy = 0; vy < n; vy++) {
    for (let vx = 0; vx < n; vx++) {
      const i = vy * n + vx
      const tx = wrapIndex(Math.floor(vx / vpt + warp.dx[i]), size)
      const ty = wrapIndex(Math.floor(vy / vpt + warp.dy[i]), size)
      const tileClass = walkClass[ty * size + tx]

      blocked[i] = Math.round(Math.min(1, Math.max(0, field[i])) * 255)
      speed[i] = tileClass === BLOCKED && blocked[i] < BLOCKED_THRESHOLD
        ? BLOCKED - 1
        : tileClass
    }
  }

  return { blocked, speed }
}
