// @ts-check

import { bilinearGrid, gridIndex } from './grid.mjs'
import { wrapAxes } from './manifest-check.mjs'

/**
 * @typedef {object} WorldSampler
 * @property {(tx: number, ty: number) => number} heightAt - Ground height, in tiles. NaN
 *   where a coordinate is not a number.
 * @property {(tx: number, ty: number) => number} blockedAt - Blocked value in `[0, 1]`.
 *   0.5 or more is blocked.
 * @property {(tx: number, ty: number) => number} speedClassAt - Speed class index of the
 *   nearest vertex. `undefined` where a coordinate is not a number, or is endless on an
 *   axis that wraps.
 * @property {(tx: number, ty: number) => number} terrainAt - Strongest terrain index of
 *   the nearest vertex. `undefined` as for `speedClassAt`.
 */

/** The stored blocked value is a byte, and the lookup answers in `[0, 1)`. */
const BLOCKED_STEPS = 256

/** Terrains stored per vertex: the four strongest, strongest first. */
const MATERIALS_PER_VERTEX = 4

/**
 * Creates lookups over a loaded world. All coordinates are in tiles.
 *
 * The grid is `vertexWidth` across and `vertexHeight` down, and the two need not be the
 * same. Each axis does what the manifest's `wrap` says of it. One that wraps repeats:
 * a whole map along is the same place. One that does not stops at its edges, and beyond
 * either edge the value at that edge holds, however far out (the last vertex of such an
 * axis is `1 / verticesPerTile` short of the map's far side, and holds from there on).
 *
 * @param {import('./world-loader.mjs').World} world - A loaded world.
 * @returns {WorldSampler} The lookups.
 * @throws {Error} When the manifest's `wrap` does not say true or false for both axes,
 *   or a grid does not hold `vertexWidth * vertexHeight` vertices.
 */
export function createWorldSampler(world) {
  const { vertexWidth, vertexHeight, verticesPerTile: vpt } = world.manifest
  const wrap = wrapAxes(world.manifest)
  const across = { size: vertexWidth, wraps: wrap.x }
  const down = { size: vertexHeight, wraps: wrap.y }
  const vertices = vertexWidth * vertexHeight

  for (const [what, found, expected] of /** @type {[string, number, number][]} */ ([
    ['heights', world.heights.length, vertices],
    ['blocked values', world.blocked.length, vertices],
    ['speed classes', world.speed.length, vertices],
    ['terrain indices', world.materialIds.length, vertices * MATERIALS_PER_VERTEX],
  ])) {
    if (found !== expected) {
      throw new Error(`${what}: found ${found}, the manifest's sizes need ${expected}`)
    }
  }

  const nearest = (/** @type {number} */ tx, /** @type {number} */ ty) =>
    gridIndex(Math.round(ty * vpt), down) * vertexWidth + gridIndex(Math.round(tx * vpt), across)

  return {
    heightAt: (tx, ty) => bilinearGrid(world.heights, across, down, tx * vpt, ty * vpt),
    blockedAt: (tx, ty) =>
      bilinearGrid(world.blocked, across, down, tx * vpt, ty * vpt) / BLOCKED_STEPS,
    speedClassAt: (tx, ty) => world.speed[nearest(tx, ty)],
    terrainAt: (tx, ty) => world.materialIds[nearest(tx, ty) * MATERIALS_PER_VERTEX],
  }
}
