// @ts-check

// The plain rule of the hedges drawn in one chunk: which stretches there are, where each
// lies, how tall it has grown and how dark its leaf is. `chunk-hedges.js` draws them, and
// where they run is `hedgesAt`, which collision asks too. Imported by relative paths, so
// this file loads under Node and the rule can be tested there.
// `native/rules/src/hedge_runs.rs` is the same rule in Rust.

import { hashInts } from '../shared/rng.mjs'
import { hedgesAt } from './hedge-rule.js'

/** How thick a hedge is, in meters. */
export const HEDGE_THICK = 1.3

/** How far a hedge's foot is sunk into the ground, in meters, so none floats on a slope. */
export const HEDGE_SINK = 0.1

/**
 * The lowest a hedge is clipped, in meters, and how much taller the tallest stands: a
 * laid and trimmed field hedgerow in northern Europe stands 1.5 to 2.5 m.
 */
export const HEDGE_LOW = 1.5
export const HEDGE_GROWTH = 1.0

/** How bright the lowest hedge's leaf is, and how much brighter each meter of height. */
export const HEDGE_SHADE = 0.85
export const HEDGE_SHADE_PER_METER = 0.3

/** Salt that makes the height hash differ from every other use of the tile hash. */
const HEIGHT_SALT = 5503

/** 2 to the power 32: a hash over this is a share from 0 up to 1. */
const HASH_RANGE = 4294967296

/**
 * @typedef {object} HedgeRun
 * @property {number} x - Middle of the stretch, east of the chunk's corner, in meters.
 * @property {number} y - Height of its foot, in meters.
 * @property {number} z - Middle of the stretch, south of the chunk's corner, in meters.
 * @property {number} turn - How far it is turned about the vertical, in radians: 0 for a
 *   stretch lying east to west along a tile's north edge, a quarter turn for one lying
 *   north to south along a west edge.
 * @property {number} length - How long it is, in meters: one tile.
 * @property {number} tall - How tall it is, in meters.
 * @property {number} thick - How thick it is, in meters.
 * @property {number} shade - What its leaf colour is multiplied by.
 */

/**
 * Lists the stretches of hedge that divide the fields inside one chunk, row by row and
 * tile by tile, a tile's west edge before its north.
 *
 * @param {{ chunkTiles: number, tileSizeMeters: number, terrains: { id: string }[] }}
 *   manifest - The world manifest.
 * @param {{ heightAt: (tx: number, ty: number) => number,
 *   terrainAt: (tx: number, ty: number) => number }} sampler - World lookups.
 * @param {number} cx - Chunk column.
 * @param {number} cy - Chunk row.
 * @returns {HedgeRun[]} The stretches; none if the chunk has no fields.
 */
export function hedgeRuns(manifest, sampler, cx, cy) {
  const { chunkTiles, tileSizeMeters: ts } = manifest
  const farm = manifest.terrains.findIndex((terrain) => terrain.id === 'farmland')
  const tilled = (/** @type {number} */ tx, /** @type {number} */ ty) =>
    sampler.terrainAt(tx + 0.5, ty + 0.5) === farm
  /** @type {HedgeRun[]} */
  const runs = []
  const run = (/** @type {number} */ tx, /** @type {number} */ ty, /** @type {number} */ turn) => {
    const tall = HEDGE_LOW
      + HEDGE_GROWTH * (hashInts(Math.round(tx * 2), Math.round(ty * 2), HEIGHT_SALT) / HASH_RANGE)

    runs.push({
      x: (tx - cx * chunkTiles) * ts,
      y: sampler.heightAt(tx, ty) * ts - HEDGE_SINK,
      z: (ty - cy * chunkTiles) * ts,
      turn,
      length: ts,
      tall,
      thick: HEDGE_THICK,
      shade: HEDGE_SHADE + HEDGE_SHADE_PER_METER * (tall - HEDGE_LOW),
    })
  }

  for (let ty = cy * chunkTiles; ty < (cy + 1) * chunkTiles; ty++) {
    for (let tx = cx * chunkTiles; tx < (cx + 1) * chunkTiles; tx++) {
      const { west, north } = hedgesAt(tilled, tx, ty)

      if (west) {
        run(tx, ty + 0.5, Math.PI / 2)
      }

      if (north) {
        run(tx + 0.5, ty, 0)
      }
    }
  }

  return runs
}
