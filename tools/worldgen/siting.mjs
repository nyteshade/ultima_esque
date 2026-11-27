// @ts-check

import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { facingStep, facingTurn, GATE_FACINGS, toMap } from '../sites/facing.mjs'
import { distanceTo } from './distance-to.mjs'
import { landmasses } from './landmasses.mjs'
import { makePlaceNames } from './names.mjs'
import { FELLED, halves, rectGap, settlementGround, tileSpan } from './site-ground.mjs'
import {
  BY_ITS_KEEP, CITADELS, leastApart, M2_PER_KM2, SETTLED_LAND_LEAST_KM2, SETTLEMENTS_PER_KM2,
} from './spacing.mjs'
import { TILE, isWater } from './tiles.mjs'

/**
 * @typedef {object} Site
 * @property {import('./sites.mjs').Place} place - The place's record in the map document.
 * @property {boolean} settlement - True for a place levelled as a yard: a town, a
 *   village, a keep, the citadel.
 * @property {number} halfX - Half its footprint along the map's x, in tiles.
 * @property {number} halfY - Half its footprint along the map's y, in tiles.
 * @property {number[] | null} gateTile - For a walled settlement: the first tile wholly
 *   outside its footprint in front of its gate, `[x, y]`, where its road begins.
 */

/** The tile that marks each kind of settlement. */
const MARK = Object.freeze({
  town: TILE.TOWN, village: TILE.VILLAGE, castle: TILE.KEEP, citadel: TILE.CITADEL_GATE,
})

/**
 * How much more one site is wanted than another, as weights in a weighted draw (an
 * ordinary site weighs 1):
 * a town where ships can come in (deep water within a few tiles of its wall, where
 * `renderer/harbour-site.js` finds a pier's mooring), or by a river, as towns grew at
 * harbours, fords and bridges; a village by fresh water and on good soil; a keep
 * within sight of the hills, holding a pass or a valley's mouth.
 */
const WANTED = Object.freeze({
  harbour: 3,
  townByRiver: 2,
  villageByWater: 1.5,
  villageOnMeadow: 0.5,
  keepByHills: 2,
})

/**
 * How near counts as near for those, in tiles from the footprint's edge: deep water
 * within five tiles (the harbour rule looks up to six out); a river within 15 (150 m);
 * water for a village within 30; hills for a keep within 25.
 */
const NEAR = Object.freeze({ harbour: 5, river: 15, villageWater: 30, hills: 25 })

/** How many towns are first sought at harbours, so the coast has its ports. */
const HARBOUR_TOWNS = 2

/** How far the scoring looks for water and hills, in tiles. */
const LOOK_REACH = 40

/**
 * How far round a settlement's footprint its forest is felled, in tiles: one, so no
 * tree's crown hangs over the wall (the widest is 21.7 m across).
 */
const FELLED_ROUND = 1

/**
 * @typedef {object} Placed
 * @property {string} kind - Its kind.
 * @property {number} x - Middle tile column.
 * @property {number} y - Middle tile row.
 * @property {string} facing - Which way its gate looks.
 * @property {number} halfX - Half its footprint along the map's x, in tiles.
 * @property {number} halfY - Half its footprint along the map's y, in tiles.
 * @property {Placed | null} lord - For a keep's village, its keep.
 */

/**
 * Sites the walled settlements of a map: the citadel on the largest landmass, then the
 * towns, the keeps, a village beside each keep, and the other villages, each on land
 * enough to feed it (`SETTLED_LAND_LEAST_KM2`), where its whole footprint lies on open
 * ground clear of water, hills and crags as `ground-rules.mjs` asks, its gate looks onto
 * ground a road can be laid on, and every other settlement stands as far off as
 * `spacing.mjs` says. Where several sites would
 * do, a weighted draw prefers the likelier: a port or a river town, a village by water,
 * a keep by the hills.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place: forest is felled
 *   round each footprint and the place's tile is written.
 * @param {number} size - Map width and height, in tiles.
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @param {object} rules
 * @param {(kind: string) => import('../sites/footprints.mjs').Footprint} rules.footprintOf
 *   - The footprint of a kind of place.
 * @param {number} rules.tileMeters - Side of a tile, in meters.
 * @param {Set<string>} used - Names already taken; new names are added.
 * @returns {{ sites: Site[], built: Uint8Array }} The settlements' sites, numbered from
 *   1, and a mask of every tile under a footprint.
 */
export function siteSettlements(grid, size, rng, rules, used) {
  const { footprintOf, tileMeters } = rules
  const kinds = /** @type {(keyof typeof MARK)[]} */ (Object.keys(MARK))
  const widest = Math.max(...kinds.map((kind) =>
    Math.max(footprintOf(kind).halfWidth, footprintOf(kind).halfDepth))) / tileMeters
  const ground = settlementGround(grid, size, tileMeters, widest)
  const built = new Uint8Array(size * size)
  const land = grid.reduce((sum, tile) => sum + (isWater(tile) ? 0 : 1), 0)
  const landKm2 = land * tileMeters * tileMeters / M2_PER_KM2
  const toDeep = distanceTo((i) => grid[i] === TILE.OPEN_SEA || grid[i] === TILE.COASTAL_WATER,
    size, LOOK_REACH)
  const toRiver = distanceTo((i) => grid[i] === TILE.RIVER, size, LOOK_REACH)
  const toWater = distanceTo((i) => grid[i] === TILE.RIVER || isWater(grid[i]), size, LOOK_REACH)
  const toHills = distanceTo((i) => grid[i] === TILE.DOWNS, size, LOOK_REACH)
  const { label, largest, sizes } = landmasses(grid, size)
  const tileKm2 = tileMeters * tileMeters / M2_PER_KM2
  /** True for a tile on land enough to feed a settlement. */
  const habitable = (/** @type {number} */ i) =>
    label[i] >= 0 && sizes[label[i]] * tileKm2 >= SETTLED_LAND_LEAST_KM2
  /** @type {Placed[]} */
  const placed = []

  /**
   * @param {string} kind - A settlement's kind.
   * @param {number} i - A tile's index.
   * @returns {number} How much a site there is wanted.
   */
  const weight = (kind, i) => {
    const edge = Math.max(footprintOf(kind).halfWidth, footprintOf(kind).halfDepth) / tileMeters

    if (kind === 'town') {
      return 1 + (toDeep[i] <= edge + NEAR.harbour ? WANTED.harbour : 0)
        + (toRiver[i] <= edge + NEAR.river ? WANTED.townByRiver : 0)
    }

    if (kind === 'village') {
      return 1 + (toWater[i] <= edge + NEAR.villageWater ? WANTED.villageByWater : 0)
        + (grid[i] === TILE.MEADOW ? WANTED.villageOnMeadow : 0)
    }

    return 1 + (kind === 'castle' && toHills[i] <= edge + NEAR.hills ? WANTED.keepByHills : 0)
  }

  /**
   * Lists where a kind of settlement could stand, in the order of a weighted draw.
   *
   * @param {string} kind - Its kind.
   * @param {(i: number) => boolean} allowed - Asked of each tile's index.
   * @returns {number[]} Tile indices, the most wanted likeliest first.
   */
  const drawn = (kind, allowed) => {
    const footprint = footprintOf(kind)
    const ways = [halves(footprint, 'south', tileMeters), halves(footprint, 'east', tileMeters)]
    /** @type {{ i: number, key: number }[]} */
    const found = []

    for (let y = 0; y < size; y++) {
      for (let x = 0; x < size; x++) {
        const i = y * size + x

        if (allowed(i) && habitable(i) && ways.some((way) => ground.fits({ x, y, ...way }))) {
          // Weighted choice without replacement: the larger key goes first.
          found.push({ i, key: rng() ** (1 / weight(kind, i)) })
        }
      }
    }

    return found.sort((a, b) => b.key - a.key).map((entry) => entry.i)
  }

  /**
   * Tries to site one settlement at a tile, its gate looking toward its nearest
   * neighbour first.
   *
   * @param {string} kind - Its kind.
   * @param {number} i - The tile's index.
   * @param {(rect: Placed) => boolean} spaced - Whether a site there stands far enough
   *   from (and, for a keep's village, near enough to) the others.
   * @param {Placed | null} [lord] - For a keep's village, its keep.
   * @returns {boolean} True if it was sited.
   */
  const trySite = (kind, i, spaced, lord = null) => {
    const footprint = footprintOf(kind)
    const x = i % size
    const y = (i - x) / size
    const neighbour = placed
      .map((other) => ({
        dx: nearestWrappedDelta(other.x, x, size), dy: nearestWrappedDelta(other.y, y, size),
      }))
      .sort((a, b) => Math.hypot(a.dx, a.dy) - Math.hypot(b.dx, b.dy))[0] ?? { dx: 0, dy: 1 }
    const toward = (/** @type {string} */ facing) =>
      facingStep(facing).x * neighbour.dx + facingStep(facing).y * neighbour.dy
    const facings = [...GATE_FACINGS].sort((a, b) =>
      toward(b) - toward(a) || GATE_FACINGS.indexOf(a) - GATE_FACINGS.indexOf(b))

    for (const facing of facings) {
      const rect = { kind, x, y, facing, lord, ...halves(footprint, facing, tileMeters) }

      if (ground.fits(rect) && spaced(rect)
        && ground.approachable(rect, footprint, facing, built)) {
        placed.push(rect)

        const [x0, x1] = tileSpan(x, rect.halfX)
        const [y0, y1] = tileSpan(y, rect.halfY)

        for (let ty = y0; ty <= y1; ty++) {
          for (let tx = x0; tx <= x1; tx++) {
            built[wrapIndex(ty, size) * size + wrapIndex(tx, size)] = 1
          }
        }

        return true
      }
    }

    return false
  }

  /**
   * @param {Placed} rect - A settlement's ground.
   * @param {Placed | null} lord - The keep it is the village of, which it may stand nearer.
   * @returns {boolean} True if it stands far enough from every other settlement.
   */
  const farEnough = (rect, lord) => placed.every((other) =>
    other === lord
    || rectGap(rect, other, size) * tileMeters >= leastApart(rect.kind, other.kind))

  /** Takes back the settlement sited last, and frees its ground. */
  const unsite = () => {
    const rect = /** @type {Placed} */ (placed.pop())
    const [x0, x1] = tileSpan(rect.x, rect.halfX)
    const [y0, y1] = tileSpan(rect.y, rect.halfY)

    for (let ty = y0; ty <= y1; ty++) {
      for (let tx = x0; tx <= x1; tx++) {
        built[wrapIndex(ty, size) * size + wrapIndex(tx, size)] = 0
      }
    }
  }

  /**
   * @param {string} kind - A kind of settlement.
   * @param {number} wanted - How many to site.
   * @param {(i: number) => boolean} allowed - Where it may stand.
   * @param {(site: Placed) => boolean} [then] - Asked once each is sited: whatever must
   *   come with it, such as a keep's village. Where that fails the site is taken back
   *   and the next tried.
   * @returns {number} How many were sited.
   */
  const siteMany = (kind, wanted, allowed, then = () => true) => {
    let sited = 0

    for (const i of drawn(kind, allowed)) {
      if (sited >= wanted) {
        break
      }

      if (trySite(kind, i, (rect) => farEnough(rect, null))) {
        if (then(placed[placed.length - 1])) {
          sited++
        }
        else {
          unsite()
        }
      }
    }

    return sited
  }

  /**
   * Sites a keep's village beside it.
   *
   * @param {Placed} lord - The keep.
   * @returns {boolean} True if a village could stand by it.
   */
  const villageBy = (lord) => {
    const reach = BY_ITS_KEEP.most / tileMeters + 2 * widest
    const near = (/** @type {Placed} */ rect) => {
      const gap = rectGap(rect, lord, size) * tileMeters

      return gap >= BY_ITS_KEEP.least && gap <= BY_ITS_KEEP.most && farEnough(rect, lord)
    }

    for (const i of drawn('village', (tile) => {
      const x = tile % size
      const y = (tile - x) / size

      return Math.abs(nearestWrappedDelta(x, lord.x, size)) <= reach
        && Math.abs(nearestWrappedDelta(y, lord.y, size)) <= reach
    })) {
      if (trySite('village', i, near, lord)) {
        return true
      }
    }

    return false
  }

  const count = (/** @type {keyof typeof SETTLEMENTS_PER_KM2} */ kind) =>
    Math.max(1, Math.round(SETTLEMENTS_PER_KM2[kind] * landKm2))
  const townEdge = Math.max(footprintOf('town').halfWidth, footprintOf('town').halfDepth) / tileMeters

  siteMany('citadel', CITADELS, (i) => label[i] === largest)

  const ports = siteMany('town', HARBOUR_TOWNS, (i) => toDeep[i] <= townEdge + NEAR.harbour)

  siteMany('town', count('town') - ports, () => true)
  siteMany('castle', count('castle'), () => true, villageBy)
  siteMany('village', count('village') - placed.filter((site) => site.kind === 'village').length,
    () => true)

  return { sites: describe(grid, size, placed, rules, rng, used), built }
}

/**
 * Turns the sited settlements into sites: names them, fells the forest round them,
 * writes their tiles and finds where each one's road begins.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {Placed[]} placed - The settlements, in the order they were sited.
 * @param {{ footprintOf: (kind: string) => import('../sites/footprints.mjs').Footprint,
 *   tileMeters: number }} rules - Footprints and the size of a tile.
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @param {Set<string>} used - Names already taken; new names are added.
 * @returns {Site[]} The sites, numbered from 1 in the order they were sited.
 */
function describe(grid, size, placed, rules, rng, used) {
  const { footprintOf, tileMeters } = rules
  const names = new Map(Object.keys(MARK).map((kind) => [
    kind,
    kind === 'citadel'
      ? ['Citadel Aurelis']
      : makePlaceNames(kind, placed.filter((site) => site.kind === kind).length, rng, used),
  ]))

  return placed.map((rect, at) => {
    const footprint = footprintOf(rect.kind)
    const step = facingStep(rect.facing)
    // The first tile wholly outside the footprint in front of the gate, in the column
    // (or row) the gate itself is in.
    const out = Math.ceil(footprint.halfDepth / tileMeters + 0.5)
    const aside = toMap(facingTurn(rect.facing), (footprint.gate?.at ?? 0) / tileMeters, 0)
    const [x0, x1] = tileSpan(rect.x, rect.halfX + FELLED_ROUND)
    const [y0, y1] = tileSpan(rect.y, rect.halfY + FELLED_ROUND)

    for (let ty = y0; ty <= y1; ty++) {
      for (let tx = x0; tx <= x1; tx++) {
        const i = wrapIndex(ty, size) * size + wrapIndex(tx, size)

        grid[i] = FELLED.get(grid[i]) ?? grid[i]
      }
    }

    if (rect.kind === 'citadel') {
      grid[rect.y * size + wrapIndex(rect.x - 1, size)] = TILE.CITADEL_WEST
      grid[rect.y * size + wrapIndex(rect.x + 1, size)] = TILE.CITADEL_EAST
    }

    grid[rect.y * size + rect.x] = MARK[/** @type {keyof typeof MARK} */ (rect.kind)]

    return {
      place: {
        n: at + 1,
        name: /** @type {string[]} */ (names.get(rect.kind)).shift() ?? rect.kind,
        kind: rect.kind,
        x: rect.x,
        y: rect.y,
        facing: rect.facing,
        footprint: { widthMeters: 2 * footprint.halfWidth, depthMeters: 2 * footprint.halfDepth },
        ...(rect.lord ? { lord: placed.indexOf(rect.lord) + 1 } : {}),
      },
      settlement: true,
      halfX: rect.halfX,
      halfY: rect.halfY,
      gateTile: footprint.gate
        ? [
          wrapIndex(rect.x + step.x * out + Math.round(aside.x), size),
          wrapIndex(rect.y + step.y * out + Math.round(aside.y), size),
        ]
        : null,
    }
  })
}

