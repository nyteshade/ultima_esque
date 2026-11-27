// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { layoutLength } from './map-scale.mjs'
import { RELIEF_RISE_TILES, reliefAt, reliefRoll } from '../relief/relief.mjs'
import { halfWidthAlong, headingAlong, pointAlong, spineLength } from './spines.mjs'

// The passes over the ranges. The tile map says only where the upland is, and how high
// it rises comes from how far into the upland a place lies (`tools/relief/relief.mjs`),
// so a pass is made where the tile map makes one: round the col, the hills of every
// range are cut back to a neck, narrowest at the col and widening along the crest either
// way, like an hourglass. The middle of the neck lies near enough the plain on both
// sides that it rises only a third of the way to the crests either side, and no crag
// stands on it. Cutting the hills round the col, whichever range they belong to, keeps
// the neck clear where a crest bends back on itself or another range comes near. A pass
// is placed where its way over is land from one side to the other, and where its col
// stands off the shore, where hills rise at all.

/**
 * @typedef {object} Pass
 * @property {number} s - How far along its range's crest line it lies, in tiles.
 * @property {number} x - Where it lies, in tiles, unwrapped.
 * @property {number} y - Where it lies, in tiles, unwrapped.
 * @property {{ x: number, y: number }} across - The way over it, across its range's
 *   crest, a unit vector.
 */

/**
 * How far apart a range's passes are, in tiles of the reference map: on Meridian about
 * 1.8 km, so a traveller is never more than half an hour's walk along a range from a way
 * over it, as the drove roads crossed the Welsh hills. Every range has at least one where
 * its land allows.
 */
const PASSES_EVERY = 90

/**
 * The neck of a pass, ground at its real size: its half-width at the col, in tiles, and
 * how much wider it grows for each tile along the crest from the col. A neck 320 m
 * across rises at its middle to under a third of a full crest's height (`reliefAt` of 16
 * tiles is 87 m, and the relief's roll takes it from 60 to 120 m), so the col of a range
 * whose tops stand at 250 to 380 m lies at a quarter to a half of their height, as
 * Wrynose (393 m) and Hardknott (393 m) cross fells of 800 to 900 m in Lakeland and the
 * Brenner (1370 m) crosses Alps of 3000 m. Widening one tile for each tile along, the
 * hills either side of the col rise to the crests at the slopes of the range's own
 * flanks, and the saddle is some 600 m long.
 */
export const PASS_NECK_TILES = 16
export const NECK_WIDENS = 1

/**
 * How far from either end of its range's crest line a col lies at the least, in tiles:
 * 600 m. The neck widens a tile for each tile along, and a range's crest stands at its
 * full height some 45 tiles in from its foot (`RELIEF_RISE_TILES`), so the range rises to
 * its full height on both sides of the col within about 30 tiles; this leaves it as long
 * again beyond that, so a pass is a way over a range and not round the end of it.
 */
const PASS_FROM_ENDS_TILES = 60

/**
 * How far round its col a pass cuts the hills back, in tiles: past the widest any range
 * reaches from its crest (`rangeReach` of the widest range, about 80 tiles on Meridian)
 * and the neck beyond that, so beyond this the neck is wider than any range.
 */
export const NECK_REACH_TILES = 100

/**
 * How far past the foot of its neck a pass's way over must be land, in tiles, so a road
 * comes up to it from open country on both sides: 100 m.
 */
const LAND_BEYOND_FOOT_TILES = 10

/**
 * How many places along its range a pass is tried at, for each pass wanted: the first
 * whose way over is clear is taken.
 */
const PASS_TRIES = 48

/**
 * How far below the crests either side of it a col stands at the least, in tiles of
 * height: ten, 100 m, so a pass is a dip through its range and not a shoulder of it.
 * The relief rolls by up to a third either way (`RELIEF_ROLL`), which could lift a col
 * and lower the crests beside it until it was barely lower than they are, so a pass is
 * placed where its col, rolled, stands this far below the crests, rolled, looked for
 * from the first figure to the second along the crest either side, in tiles: where the
 * neck has widened to the range's full width and beyond.
 */
const COL_BELOW_CRESTS_TILES = 10
const CRESTS_LOOKED_FOR = Object.freeze({ from: 30, to: 60 })

/**
 * How wide the neck of a pass lets the hills be at a tile: the half-width of the hills
 * across the crest there, in tiles, or `Infinity` beyond the pass's reach.
 *
 * @param {Pass} pass - The pass.
 * @param {number} x - The tile's middle, in tiles.
 * @param {number} y - The tile's middle, in tiles.
 * @param {number} size - Map width and height, in tiles.
 * @returns {{ half: number, across: number }} The neck's half-width there and how far
 *   the tile lies across the crest from the col, both in tiles.
 */
export function neckAt(pass, x, y, size) {
  const dx = nearestWrappedDelta(x, pass.x, size)
  const dy = nearestWrappedDelta(y, pass.y, size)

  if (Math.hypot(dx, dy) > NECK_REACH_TILES) {
    return { half: Infinity, across: 0 }
  }

  const across = Math.abs(dx * pass.across.x + dy * pass.across.y)
  const along = Math.abs(dy * pass.across.x - dx * pass.across.y)

  return { half: PASS_NECK_TILES + NECK_WIDENS * along, across }
}

/**
 * Says whether a pass may lie at a point of a range: whether its col stands off the
 * shore, where hills rise; whether its way over, from beyond the neck's foot on one side
 * to beyond it on the other, is all land; and whether its col, as the relief rolls it,
 * stands well below the range's crests either side (`COL_BELOW_CRESTS_TILES`).
 *
 * @param {import('./spines.mjs').Spine} crest - The range's crest line.
 * @param {number} s - How far along it the pass lies, in tiles.
 * @param {number} size - Map width and height, in tiles.
 * @param {{ land: (i: number) => boolean, hilly: (i: number) => boolean }} ground - True
 *   for a tile of land, and for one off the shore, where hills may rise.
 * @returns {boolean} True if a pass may lie there.
 */
function crossable(crest, s, size, ground) {
  const at = pointAlong(crest, s)
  const heading = headingAlong(crest, s)
  const over = PASS_NECK_TILES + LAND_BEYOND_FOOT_TILES
  const tile = (/** @type {number} */ t) =>
    wrapIndex(Math.round(at.y + heading.x * t), size) * size
      + wrapIndex(Math.round(at.x - heading.y * t), size)

  if (!ground.hilly(tile(0))) {
    return false
  }

  for (let t = -over; t <= over; t++) {
    if (!ground.land(tile(t))) {
      return false
    }
  }

  const rolled = (/** @type {{ x: number, y: number }} */ point, /** @type {number} */ inward) =>
    reliefAt(Math.min(inward, RELIEF_RISE_TILES))
      * reliefRoll(wrapIndex(Math.round(point.x), size), wrapIndex(Math.round(point.y), size), size)
  const col = rolled(at, PASS_NECK_TILES)

  return [-1, 1].every((side) => {
    let highest = 0

    for (let along = CRESTS_LOOKED_FOR.from; along <= CRESTS_LOOKED_FOR.to; along++) {
      const there = s + side * along

      if (there >= 0 && there <= spineLength(crest)) {
        highest = Math.max(highest,
          rolled(pointAlong(crest, there), halfWidthAlong(crest, there)))
      }
    }

    return col <= highest - COL_BELOW_CRESTS_TILES
  })
}

/**
 * Places the passes of every continent's range, kept off its ends (`PASS_FROM_ENDS_TILES`):
 * as many as its length
 * gives, each at the first of several places near its share of the way where it may lie
 * (`crossable`). The ranges are changed in place.
 *
 * @param {import('./ranges.mjs').Range[]} ranges - The ranges; an island's hills are
 *   given none.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @param {{ land: (i: number) => boolean, hilly: (i: number) => boolean }} ground - True
 *   for a tile of land, and for one off the shore, where hills may rise, as the land lies
 *   before the passes cut the ranges.
 */
export function placePasses(ranges, size, seed, ground) {
  const rng = mulberry32(seed + 9600)

  for (const range of ranges.filter((each) => each.crossed)) {
    const length = spineLength(range.spine)
    const usable = length - 2 * PASS_FROM_ENDS_TILES
    const count = Math.max(1, Math.floor(usable / layoutLength(PASSES_EVERY, size)))

    for (let at = 0; at < count && usable > 0; at++) {
      for (let tries = 0; tries < PASS_TRIES; tries++) {
        const s = PASS_FROM_ENDS_TILES + usable * (at + rng()) / count

        if (crossable(range.spine, s, size, ground)) {
          const heading = headingAlong(range.spine, s)

          range.passes.push({
            s, ...pointAlong(range.spine, s), across: { x: -heading.y, y: heading.x },
          })
          break
        }
      }
    }
  }
}

/**
 * Lists the passes of every range: the middle of each, on the map, and the way over it.
 *
 * @param {import('./ranges.mjs').Range[]} ranges - The ranges.
 * @param {number} size - Map width and height, in tiles.
 * @returns {{ x: number, y: number, across: { x: number, y: number } }[]} Each pass's
 *   middle, in tiles on the map, and the way over it, a unit vector.
 */
export function waysOver(ranges, size) {
  return ranges.flatMap(({ passes }) => passes.map((pass) => ({
    x: wrapIndex(pass.x, size),
    y: wrapIndex(pass.y, size),
    across: pass.across,
  })))
}
