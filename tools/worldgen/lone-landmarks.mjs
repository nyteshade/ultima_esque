// @ts-check

import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { distanceTo } from './distance-to.mjs'
import { makePlaceNames } from './names.mjs'
import { rectGap, siteRect, tileSpan } from './site-ground.mjs'
import {
  LONE_APART, LONE_FROM_ROAD, LONE_OFF_ROAD, LONE_OFF_WALLS, LONE_PER_KM2,
  LONE_SAME_KIND_APART, M2_PER_KM2,
} from './spacing.mjs'
import { TILE, isWalkableLand, isWater } from './tiles.mjs'

/** Open ground a lone landmark can stand on. */
const OPEN_GROUND = new Set([TILE.MEADOW, TILE.HEATH, TILE.SAVANNA, TILE.TUNDRA, TILE.DESERT])

/** The tile that marks each kind of lone landmark. */
const MARK = Object.freeze({
  shrine: TILE.SHRINE, cave: TILE.CAVE, ruins: TILE.RUINS, menhir: TILE.MENHIR,
})

/**
 * How much likelier a cave is where the hills break into crags (a crag on a corner of
 * its tile) than on any other hillside: caves open in the hills, most often under the
 * crags, as in limestone country, and sometimes in a plain hillside, as the Mendip caves
 * open in rolling downland. A weight in a weighted draw, against 1.
 */
const CAVE_UNDER_CRAGS = 6

/** Ground nothing is set on: the roads, the fields and the water. */
const KEPT_CLEAR = new Set([TILE.ROAD, TILE.BRIDGE, TILE.FARMLAND, TILE.RIVER])

/**
 * The square a lone landmark takes, whichever of the eight ways it is turned, in tiles
 * from its middle.
 *
 * @param {import('../sites/footprints.mjs').Footprint} footprint - Its model's footprint.
 * @param {number} tileMeters - Side of a tile, in meters.
 * @returns {number} Half the side of the square.
 */
export function loneHalf(footprint, tileMeters) {
  return Math.hypot(footprint.halfWidth, footprint.halfDepth) / tileMeters
}

/**
 * Sets the lone landmarks on a map whose settlements, fields and roads are laid: shrines
 * on open ground, caves in the hills, most often where they break into crags, ruins on
 * open ground (the keeps, chapels and farms they were stood wherever people lived) and
 * menhirs on open ground, as many as `spacing.mjs` gives the land, each out of every
 * settlement's fields, within a few minutes' walk of a road, and the only one of its
 * kind round about.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place: each landmark's
 *   tile is written.
 * @param {number} size - Map width and height, in tiles.
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @param {{ footprintOf: (kind: string) => import('../sites/footprints.mjs').Footprint,
 *   tileMeters: number }} rules - Footprints and the size of a tile.
 * @param {Set<string>} used - Names already taken; new names are added.
 * @param {import('./siting.mjs').Site[]} settlements - The settlements' sites.
 * @param {Uint8Array} built - 1 under every footprint; the landmarks' squares are added.
 * @returns {import('./siting.mjs').Site[]} The landmarks' sites, numbered on from the
 *   settlements.
 */
export function siteLoneLandmarks(grid, size, rng, rules, used, settlements, built) {
  const { footprintOf, tileMeters } = rules
  const at = (/** @type {number} */ x, /** @type {number} */ y) =>
    grid[wrapIndex(y, size) * size + wrapIndex(x, size)]
  const landAround = (/** @type {number} */ x, /** @type {number} */ y) =>
    isWalkableLand(at(x - 1, y)) && isWalkableLand(at(x + 1, y))
    && isWalkableLand(at(x, y - 1)) && isWalkableLand(at(x, y + 1))
  const underCrags = (/** @type {number} */ x, /** @type {number} */ y) =>
    [at(x - 1, y - 1), at(x + 1, y - 1), at(x - 1, y + 1), at(x + 1, y + 1)]
      .includes(TILE.CRAGS)
  /** @type {Record<string, (x: number, y: number) => boolean>} */
  const grounds = {
    shrine: (x, y) => OPEN_GROUND.has(at(x, y)) && landAround(x, y),
    cave: (x, y) => at(x, y) === TILE.DOWNS && landAround(x, y),
    ruins: (x, y) => OPEN_GROUND.has(at(x, y)) && landAround(x, y),
    menhir: (x, y) => OPEN_GROUND.has(at(x, y)) && landAround(x, y),
  }
  /** @type {Record<string, (x: number, y: number) => number>} */
  const weights = {
    shrine: () => 1,
    cave: (x, y) => (underCrags(x, y) ? CAVE_UNDER_CRAGS : 1),
    ruins: () => 1,
    menhir: () => 1,
  }
  const land = grid.reduce((sum, tile) => sum + (isWater(tile) ? 0 : 1), 0)
  const landKm2 = land * tileMeters * tileMeters / M2_PER_KM2
  const toRoad = distanceTo((i) => grid[i] === TILE.ROAD || grid[i] === TILE.BRIDGE,
    size, LONE_FROM_ROAD / tileMeters)
  /** @type {{ kind: string, x: number, y: number, half: number }[]} */
  const placed = []

  for (const kind of /** @type {(keyof typeof MARK)[]} */ (Object.keys(MARK))) {
    const half = loneHalf(footprintOf(kind), tileMeters)
    const wanted = Math.max(1, Math.round(LONE_PER_KM2[kind] * landKm2))
    /** @type {{ x: number, y: number, key: number }[]} */
    const candidates = []

    for (let y = 0; y < size; y++) {
      for (let x = 0; x < size; x++) {
        const road = toRoad[y * size + x] * tileMeters

        if (road <= LONE_FROM_ROAD && road >= LONE_OFF_ROAD + half * tileMeters
          && grounds[kind](x, y)) {
          // Weighted choice without replacement: the larger key goes first.
          candidates.push({ x, y, key: rng() ** (1 / weights[kind](x, y)) })
        }
      }
    }

    candidates.sort((a, b) => b.key - a.key)

    for (const { x, y } of candidates) {
      if (placed.filter((other) => other.kind === kind).length >= wanted) {
        break
      }

      const square = { x, y, halfX: half, halfY: half }
      const [x0, x1] = tileSpan(x, half)
      const [y0, y1] = tileSpan(y, half)
      let free = true

      for (let ty = y0; ty <= y1 && free; ty++) {
        for (let tx = x0; tx <= x1 && free; tx++) {
          free = built[wrapIndex(ty, size) * size + wrapIndex(tx, size)] === 0
            && !KEPT_CLEAR.has(at(tx, ty)) && !isWater(at(tx, ty))
        }
      }

      const spaced = free
        && settlements.every((site) =>
          rectGap(square, siteRect(site), size) * tileMeters >= LONE_OFF_WALLS)
        && placed.every((other) => Math.hypot(
          nearestWrappedDelta(x, other.x, size), nearestWrappedDelta(y, other.y, size),
        ) * tileMeters >= (other.kind === kind ? LONE_SAME_KIND_APART : LONE_APART))

      if (!spaced) {
        continue
      }

      placed.push({ kind, x, y, half })

      for (let ty = y0; ty <= y1; ty++) {
        for (let tx = x0; tx <= x1; tx++) {
          built[wrapIndex(ty, size) * size + wrapIndex(tx, size)] = 1
        }
      }
    }
  }

  const names = new Map(Object.keys(MARK).map((kind) =>
    [kind, makePlaceNames(kind, placed.filter((site) => site.kind === kind).length, rng, used)]))

  return placed.map((site, at) => {
    const footprint = footprintOf(site.kind)

    grid[site.y * size + site.x] = MARK[/** @type {keyof typeof MARK} */ (site.kind)]

    return {
      place: {
        n: settlements.length + at + 1,
        name: /** @type {string[]} */ (names.get(site.kind)).shift() ?? site.kind,
        kind: site.kind,
        x: site.x,
        y: site.y,
        footprint: { widthMeters: 2 * footprint.halfWidth, depthMeters: 2 * footprint.halfDepth },
      },
      settlement: false,
      halfX: site.half,
      halfY: site.half,
      gateTile: null,
    }
  })
}
