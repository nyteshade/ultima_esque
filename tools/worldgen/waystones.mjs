// @ts-check

import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { distanceTo } from './distance-to.mjs'
import { loneHalf } from './lone-landmarks.mjs'
import { rectGap, siteRect, tileSpan } from './site-ground.mjs'
import {
  LONE_APART, STONE_FROM_ROAD, STONE_OFF_ROAD, STONE_OFF_WALLS, STONE_SERVES, STONES_APART,
  WAYSTONES,
} from './spacing.mjs'
import { TILE, isWalkableLand, isWater } from './tiles.mjs'

/** Open ground a waystone can stand on. */
const OPEN_GROUND = new Set([TILE.MEADOW, TILE.HEATH, TILE.SAVANNA, TILE.TUNDRA, TILE.DESERT])

/** The rings the stones are numbered in: the first eight are one, the next eight the other. */
const RINGS = 2

/**
 * Once every settlement has a stone, the rest are spread over the land, which is looked
 * at every this many tiles for the place farthest from any stone.
 */
const LAND_SAMPLE_TILES = 8

/** A coin's toss: which of a pair goes to the first ring. */
const EVEN_CHANCE = 0.5

/**
 * Sets the sixteen waystones on a map whose settlements, roads and lone landmarks are
 * laid, and numbers them into their two rings.
 *
 * Each stone stands on open ground within a few minutes' walk of a road, off the road
 * and out of every settlement's fields (`spacing.mjs`). They are chosen as a traveller
 * would want them: first, again and again, a stone for the settlement farthest from any
 * stone, at the place within a quarter of an hour's walk of it that serves the most
 * settlements still unserved (or, where none is that near, the nearest place a stone can
 * stand), until every settlement has one within a quarter of an hour's walk; then the
 * rest where the land is farthest from any stone. The stones are then paired, each with
 * its nearest, and the two of a pair go to different rings, so each ring of eight is
 * spread over the map as the sixteen are.
 *
 * @param {Uint8Array} grid - Row-major tile numbers.
 * @param {number} size - Map width and height, in tiles.
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @param {{ footprintOf: (kind: string) => import('../sites/footprints.mjs').Footprint,
 *   tileMeters: number, gateKind: string }} rules - Footprints, the size of a tile and
 *   the kind of landmark a waystone is.
 * @param {import('./siting.mjs').Site[]} sites - Every settlement's and lone landmark's
 *   site.
 * @param {Uint8Array} built - 1 under every footprint; the stones' squares are added.
 * @returns {number[][]} The stones' tiles `[x, y]`, in the order of their numbers.
 * @throws {Error} When fewer than sixteen places can take a stone.
 */
export function siteWaystones(grid, size, rng, rules, sites, built) {
  const { tileMeters } = rules
  const half = loneHalf(rules.footprintOf(rules.gateKind), tileMeters)
  const at = (/** @type {number} */ x, /** @type {number} */ y) =>
    grid[wrapIndex(y, size) * size + wrapIndex(x, size)]
  const toRoad = distanceTo((i) => grid[i] === TILE.ROAD || grid[i] === TILE.BRIDGE,
    size, STONE_FROM_ROAD / tileMeters)
  const settlements = sites.filter((site) => site.settlement)
  const lone = sites.filter((site) => !site.settlement)
  const apart = (/** @type {number[]} */ [ax, ay], /** @type {number[]} */ [bx, by]) =>
    Math.hypot(nearestWrappedDelta(ax, bx, size), nearestWrappedDelta(ay, by, size)) * tileMeters
  /** @type {number[][]} */
  const candidates = []

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const road = toRoad[y * size + x] * tileMeters
      const square = { x, y, halfX: half, halfY: half }

      if (road > STONE_FROM_ROAD || road < STONE_OFF_ROAD + half * tileMeters
        || !OPEN_GROUND.has(at(x, y)) || !isWalkableLand(at(x - 1, y))
        || !isWalkableLand(at(x + 1, y)) || !isWalkableLand(at(x, y - 1))
        || !isWalkableLand(at(x, y + 1))) {
        continue
      }

      const [x0, x1] = tileSpan(x, half)
      const [y0, y1] = tileSpan(y, half)
      let free = true

      for (let ty = y0; ty <= y1 && free; ty++) {
        for (let tx = x0; tx <= x1 && free; tx++) {
          free = built[wrapIndex(ty, size) * size + wrapIndex(tx, size)] === 0
            && OPEN_GROUND.has(at(tx, ty))
        }
      }

      if (free
        && settlements.every((site) =>
          rectGap(square, siteRect(site), size) * tileMeters >= STONE_OFF_WALLS)
        && lone.every((site) => rectGap(square, siteRect(site), size) * tileMeters >= LONE_APART)) {
        candidates.push([x, y])
      }
    }
  }

  /** @type {number[][]} */
  const stones = []
  const nearestStone = (/** @type {number[]} */ point) =>
    Math.min(Infinity, ...stones.map((stone) => apart(point, stone)))
  /**
   * @param {number[]} point - Where a stone is wanted.
   * @returns {number[] | undefined} The nearest place to it a stone can stand.
   */
  const nearestCandidate = (point) => {
    let best
    let bestDistance = Infinity

    for (const candidate of candidates) {
      const distance = apart(candidate, point)

      if (distance < bestDistance && nearestStone(candidate) >= STONES_APART) {
        best = candidate
        bestDistance = distance
      }
    }

    return best
  }

  // First the settlements, the one worst served first, until each has a stone near it or
  // no stone can come nearer it.
  const unserved = settlements.map((site) => [site.place.x, site.place.y])
  /**
   * @param {number[]} point - The settlement worst served.
   * @returns {number[] | undefined} Where a stone serves it and, of the places that do,
   *   the one that serves the most settlements not yet served; the nearer of two that
   *   serve as many. Where no place serves it, the nearest place to it a stone can stand.
   */
  const bestCandidate = (point) => {
    const waiting = unserved.filter((other) => nearestStone(other) > STONE_SERVES)
    let best
    let bestServes = 0
    let bestDistance = Infinity

    for (const candidate of candidates) {
      const distance = apart(candidate, point)

      if (distance > STONE_SERVES || nearestStone(candidate) < STONES_APART) {
        continue
      }

      const serves = waiting.filter((other) => apart(candidate, other) <= STONE_SERVES).length

      if (serves > bestServes || (serves === bestServes && distance < bestDistance)) {
        best = candidate
        bestServes = serves
        bestDistance = distance
      }
    }

    return best ?? nearestCandidate(point)
  }

  while (stones.length < WAYSTONES) {
    const worst = unserved
      .map((point) => ({ point, distance: nearestStone(point) }))
      .filter((entry) => entry.distance > STONE_SERVES)
      .sort((a, b) => b.distance - a.distance)[0]

    if (!worst) {
      break
    }

    const stone = bestCandidate(worst.point)

    unserved.splice(unserved.indexOf(worst.point), 1)

    if (stone && apart(stone, worst.point) < worst.distance) {
      stones.push(stone)
    }
  }

  // Then the land farthest from any stone.
  const landPoints = []

  for (let y = 0; y < size; y += LAND_SAMPLE_TILES) {
    for (let x = 0; x < size; x += LAND_SAMPLE_TILES) {
      if (!isWater(at(x, y))) {
        landPoints.push([x, y])
      }
    }
  }

  while (stones.length < WAYSTONES) {
    const farthest = landPoints
      .map((point) => ({ point, distance: nearestStone(point) }))
      .sort((a, b) => b.distance - a.distance)
    let stone

    for (let at = 0; at < farthest.length && !stone; at++) {
      stone = nearestCandidate(farthest[at].point)
    }

    if (!stone) {
      throw new Error(`Only ${stones.length} of the ${WAYSTONES} waystones have a place to stand`)
    }

    stones.push(stone)
  }

  for (const [x, y] of stones) {
    const [x0, x1] = tileSpan(x, half)
    const [y0, y1] = tileSpan(y, half)

    for (let ty = y0; ty <= y1; ty++) {
      for (let tx = x0; tx <= x1; tx++) {
        built[wrapIndex(ty, size) * size + wrapIndex(tx, size)] = 1
      }
    }
  }

  return intoRings(stones, apart, rng)
}

/**
 * Splits the stones into two rings: pairs each with its nearest, closest pairs first,
 * and sends one of each pair to each ring, so each ring covers the map. Each ring is
 * then numbered from north to south.
 *
 * @param {number[][]} stones - The stones' tiles.
 * @param {(a: number[], b: number[]) => number} apart - Distance between two tiles.
 * @param {() => number} rng - Random numbers in `[0, 1)`.
 * @returns {number[][]} The stones in the order of their numbers.
 */
function intoRings(stones, apart, rng) {
  const pairs = []
  const left = new Set(stones)

  for (const [a, b] of stones.flatMap((a, i) => stones.slice(i + 1).map((b) => [a, b]))
    .sort((p, q) => apart(p[0], p[1]) - apart(q[0], q[1]))) {
    if (left.has(a) && left.has(b)) {
      pairs.push(rng() < EVEN_CHANCE ? [a, b] : [b, a])
      left.delete(a)
      left.delete(b)
    }
  }

  const byPlace = (/** @type {number[]} */ a, /** @type {number[]} */ b) =>
    a[1] - b[1] || a[0] - b[0]

  return Array.from({ length: RINGS }, (_, ring) =>
    pairs.map((pair) => pair[ring]).sort(byPlace)).flat()
}
