// @ts-check

import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { facingStep } from '../sites/facing.mjs'
import {
  APRON_METERS, CRAG_KEEP_OFF_METERS, HILL_KEEP_OFF_METERS, WATER_KEEP_OFF_METERS,
} from '../sites/ground-rules.mjs'
import { tallyTiles } from './tile-tally.mjs'
import { TILE } from './tiles.mjs'

/** Open ground a settlement can be founded on as it lies. */
export const OPEN = new Set([TILE.MEADOW, TILE.HEATH, TILE.SAVANNA, TILE.TUNDRA, TILE.DESERT])

/**
 * Forest a settlement fells to make room, and the open ground of the same country that
 * is left where it stood.
 */
export const FELLED = new Map([
  [TILE.WOODLAND, TILE.MEADOW],
  [TILE.TAIGA, TILE.TUNDRA],
  [TILE.JUNGLE, TILE.SAVANNA],
])

/**
 * Ground no settlement's footprint may come near, and how near, from `ground-rules.mjs`:
 * water, rivers and marsh, whose shores and banks the levelling must not move; hills;
 * and crags and emberfields, which the levelling would cut into a cliff.
 */
const KEPT_OFF = Object.freeze([
  {
    meters: WATER_KEEP_OFF_METERS,
    tiles: new Set([
      TILE.OPEN_SEA, TILE.COASTAL_WATER, TILE.SHALLOWS, TILE.RIVER, TILE.BRIDGE, TILE.FEN,
    ]),
  },
  { meters: HILL_KEEP_OFF_METERS, tiles: new Set([TILE.DOWNS]) },
  { meters: CRAG_KEEP_OFF_METERS, tiles: new Set([TILE.CRAGS, TILE.EMBERFIELD]) },
])

/**
 * How far out from a gate, and how far to each side of it, the ground must be such as a
 * road can be laid on, in tiles: six out, past the apron and the keep-off, so a gate
 * does not look straight into a pond or a hillside; one aside, a road's own width.
 */
const GATE_APPROACH = Object.freeze({ out: 6, aside: 1 })

/** Ground no road is laid on, so no gate looks onto it. */
const NO_APPROACH = new Set([
  TILE.OPEN_SEA, TILE.COASTAL_WATER, TILE.SHALLOWS, TILE.RIVER, TILE.BRIDGE, TILE.FEN,
  TILE.DOWNS, TILE.CRAGS, TILE.EMBERFIELD,
])

/**
 * @typedef {object} Rect
 * @property {number} x - Middle tile column: the rectangle's middle is half a tile on.
 * @property {number} y - Middle tile row.
 * @property {number} halfX - Half the rectangle along the map's x, in tiles.
 * @property {number} halfY - Half the rectangle along the map's y, in tiles.
 */

/**
 * The first and last tile a rectangle about a tile's middle touches along one axis.
 *
 * @param {number} middle - The tile it is about.
 * @param {number} half - Half the rectangle, in tiles.
 * @returns {number[]} `[first, last]`, both touched.
 */
export function tileSpan(middle, half) {
  return [Math.floor(middle + 0.5 - half), Math.ceil(middle + 0.5 + half) - 1]
}

/**
 * @param {Rect} a - One rectangle.
 * @param {Rect} b - Another.
 * @param {number} size - Map width and height, in tiles.
 * @returns {number} How far apart their edges are, the nearest way round the map, in
 *   tiles; 0 where they touch or overlap.
 */
export function rectGap(a, b, size) {
  const clearX = Math.abs(nearestWrappedDelta(a.x, b.x, size)) - a.halfX - b.halfX
  const clearY = Math.abs(nearestWrappedDelta(a.y, b.y, size)) - a.halfY - b.halfY

  return Math.hypot(Math.max(0, clearX), Math.max(0, clearY))
}

/**
 * @param {{ place: { x: number, y: number }, halfX: number, halfY: number }} site - A
 *   site, as `siting.mjs` describes it.
 * @returns {Rect} The ground its footprint covers.
 */
export function siteRect(site) {
  return { x: site.place.x, y: site.place.y, halfX: site.halfX, halfY: site.halfY }
}

/**
 * @param {import('../sites/footprints.mjs').Footprint} footprint - A model's footprint.
 * @param {string} facing - Which way its front looks.
 * @param {number} tileMeters - Side of a tile, in meters.
 * @returns {{ halfX: number, halfY: number }} Half its ground along the map's axes, in
 *   tiles.
 */
export function halves(footprint, facing, tileMeters) {
  const step = facingStep(facing)
  const across = footprint.halfWidth / tileMeters
  const along = footprint.halfDepth / tileMeters

  return step.x === 0 ? { halfX: across, halfY: along } : { halfX: along, halfY: across }
}

/**
 * The ground of a map as a settlement sees it: whether a footprint can be laid at a
 * tile, and whether a road can be led out from its gate.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} tileMeters - Side of a tile, in meters.
 * @param {number} widest - The most a footprint reaches from its middle, in tiles.
 * @returns {{ fits: (rect: Rect) => boolean,
 *   approachable: (rect: Rect, footprint: import('../sites/footprints.mjs').Footprint,
 *     facing: string, built: Uint8Array) => boolean }} The two questions.
 */
export function settlementGround(grid, size, tileMeters, widest) {
  const farthest = Math.max(...KEPT_OFF.map((rule) => rule.meters)) / tileMeters
  // The widest rectangle asked: a footprint and its farthest keep-off each side, and a
  // tile over each side for the tiles its edges fall in.
  const reach = 2 * Math.ceil(widest + farthest) + 4
  const unbuildable = tallyTiles((i) => !OPEN.has(grid[i]) && !FELLED.has(grid[i]), size, reach)
  const tallies = KEPT_OFF.map(({ meters, tiles }) => ({
    tiles: meters / tileMeters,
    tally: tallyTiles((i) => tiles.has(grid[i]), size, reach),
  }))
  const none = (/** @type {import('./tile-tally.mjs').TileTally} */ tally,
    /** @type {Rect} */ rect, /** @type {number} */ beyond) => {
    const [x0, x1] = tileSpan(rect.x, rect.halfX + beyond)
    const [y0, y1] = tileSpan(rect.y, rect.halfY + beyond)

    return tally.count(x0, y0, x1, y1) === 0
  }

  return {
    fits: (rect) => none(unbuildable, rect, 0)
      && tallies.every(({ tiles, tally }) => none(tally, rect, tiles)),
    approachable(rect, footprint, facing, built) {
      const step = facingStep(facing)
      const from = Math.ceil(footprint.halfDepth / tileMeters + 0.5)

      for (let out = from; out < from + GATE_APPROACH.out; out++) {
        for (let aside = -GATE_APPROACH.aside; aside <= GATE_APPROACH.aside; aside++) {
          const i = wrapIndex(rect.y + step.y * out + step.x * aside, size) * size
            + wrapIndex(rect.x + step.x * out + step.y * aside, size)

          if (NO_APPROACH.has(grid[i]) || built[i] === 1) {
            return false
          }
        }
      }

      return true
    },
  }
}

/** A settlement's apron: how far round its footprint its ground is blended, in tiles. */
export function apronTiles(/** @type {number} */ tileMeters) {
  return APRON_METERS / tileMeters
}
