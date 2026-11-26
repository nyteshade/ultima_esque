// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'
import { nearestWrappedDelta, wrapIndex } from '../../shared/wrap.mjs'
import { makePlaceNames } from './names.mjs'
import { TILE, isWalkableLand, isWater } from './tiles.mjs'

/**
 * @typedef {object} Place
 * @property {number} n - 1-based place number.
 * @property {string} name - Display name.
 * @property {string} kind - Landmark kind, matching the terrain catalog.
 * @property {number} x - Tile x.
 * @property {number} y - Tile y.
 */

/** How many of each site to place for every 256×256 tiles of map. */
const PER_256 = Object.freeze({
  town: 6,
  village: 4,
  castle: 2,
  shrine: 4,
  cave: 4,
  ruins: 1.5,
  menhir: 0.75,
  gate: 4,
  bridge: 10,
})

/** Ground a settlement can be founded on. */
const OPEN_GROUND = new Set([TILE.MEADOW, TILE.HEATH, TILE.SAVANNA, TILE.TUNDRA, TILE.DESERT])

/**
 * Places bridges, landmarks and waystones on a painted map.
 *
 * @param {Uint8Array} grid - Row-major tile numbers, changed in place.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} seed - Generator seed.
 * @returns {{ places: Place[], gates: number[][] }} Named places and waystone positions.
 */
export function placeSites(grid, size, seed) {
  const rng = mulberry32(seed + 4000)
  const at = (/** @type {number} */ x, /** @type {number} */ y) =>
    grid[wrapIndex(y, size) * size + wrapIndex(x, size)]
  const set = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ tile) => {
    grid[wrapIndex(y, size) * size + wrapIndex(x, size)] = tile
  }
  /** @type {number[][]} */
  const taken = []

  /**
   * @param {(x: number, y: number) => boolean} test - Accepts a tile as a candidate.
   * @param {number} count - How many sites to pick.
   * @param {number} spacing - Minimum distance to every site picked so far, in tiles.
   * @returns {number[][]} Picked `[x, y]` pairs.
   */
  const pick = (test, count, spacing) => {
    const candidates = []

    for (let y = 0; y < size; y++) {
      for (let x = 0; x < size; x++) {
        if (test(x, y)) {
          candidates.push([x, y])
        }
      }
    }

    for (let i = candidates.length - 1; i > 0; i--) {
      const j = Math.floor(rng() * (i + 1))

      ;[candidates[i], candidates[j]] = [candidates[j], candidates[i]]
    }

    const picked = []

    for (const [x, y] of candidates) {
      if (picked.length >= count) {
        break
      }

      const clear = taken.every(([tx, ty]) => Math.hypot(
        nearestWrappedDelta(x, tx, size),
        nearestWrappedDelta(y, ty, size),
      ) >= spacing)

      if (clear) {
        picked.push([x, y])
        taken.push([x, y])
      }
    }

    return picked
  }

  const landAround = (/** @type {number} */ x, /** @type {number} */ y) =>
    isWalkableLand(at(x - 1, y)) && isWalkableLand(at(x + 1, y))
    && isWalkableLand(at(x, y - 1)) && isWalkableLand(at(x, y + 1))
  const openGround = (/** @type {number} */ x, /** @type {number} */ y) =>
    OPEN_GROUND.has(at(x, y)) && landAround(x, y)

  /**
   * Finds straits: one to three water tiles in a row with walkable land at both ends and
   * no land beside the middle tile. The middle tile becomes the bridge and the rest of
   * the gap is filled from the nearer bank, so every strait is one bridge wide.
   *
   * @type {Map<number, number[][]>} Bridge tile index → `[x, y, tile]` fills.
   */
  const straits = new Map()

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      for (const [sx, sy] of [[1, 0], [0, 1]]) {
        if (!isWalkableLand(at(x - sx, y - sy))) {
          continue
        }

        let gap = 0

        while (gap < 4 && isWater(at(x + sx * gap, y + sy * gap))
          && at(x + sx * gap, y + sy * gap) !== TILE.OPEN_SEA) {
          gap++
        }

        const middle = Math.floor((gap - 1) / 2)
        const mx = x + sx * middle
        const my = y + sy * middle

        if (gap < 1 || gap > 3 || !isWalkableLand(at(x + sx * gap, y + sy * gap))
          || isWalkableLand(at(mx + sy, my + sx)) || isWalkableLand(at(mx - sy, my - sx))
          || !(isWater(at(mx + sy, my + sx)) || isWater(at(mx - sy, my - sx)))) {
          continue
        }

        const fills = []

        for (let step = 0; step < gap; step++) {
          if (step !== middle) {
            const bank = step < middle ? at(x - sx, y - sy) : at(x + sx * gap, y + sy * gap)

            fills.push([x + sx * step, y + sy * step, bank])
          }
        }

        straits.set(wrapIndex(my, size) * size + wrapIndex(mx, size), fills)
      }
    }
  }

  const bridges = Math.round(PER_256.bridge * (size / 256) ** 2)

  for (const [x, y] of pick((px, py) => straits.has(py * size + px), bridges, 6)) {
    for (const [fx, fy, tile] of straits.get(y * size + x) ?? []) {
      set(fx, fy, tile)
    }

    set(x, y, TILE.BRIDGE)
  }

  taken.length = 0

  /** @type {Place[]} */
  const places = []
  /** @type {Set<string>} */
  const used = new Set()
  const area = (size / 256) ** 2

  /**
   * @param {string} kind - Landmark kind.
   * @param {number} tile - Tile number to write.
   * @param {(x: number, y: number) => boolean} test - Candidate test.
   * @param {number} spacing - Minimum spacing, in tiles.
   */
  const settle = (kind, tile, test, spacing) => {
    const wanted = Math.round(PER_256[/** @type {keyof typeof PER_256} */ (kind)] * area)
    const names = makePlaceNames(kind, wanted, rng, used)

    pick(test, wanted, spacing).forEach(([x, y], index) => {
      set(x, y, tile)
      places.push({ n: places.length + 1, name: names[index], kind, x, y })
    })
  }

  const citadelSpot = (/** @type {number} */ x, /** @type {number} */ y) => {
    for (let dy = -1; dy <= 1; dy++) {
      for (let dx = -2; dx <= 2; dx++) {
        if (at(x + dx, y + dy) !== TILE.MEADOW) {
          return false
        }
      }
    }

    return true
  }

  for (const [x, y] of pick(citadelSpot, 1, 0)) {
    set(x - 1, y, TILE.CITADEL_WEST)
    set(x, y, TILE.CITADEL_GATE)
    set(x + 1, y, TILE.CITADEL_EAST)
    places.push({ n: places.length + 1, name: 'Citadel Aurelis', kind: 'citadel', x, y })
  }

  settle('town', TILE.TOWN, openGround, 16)
  settle('castle', TILE.KEEP, openGround, 16)
  settle('village', TILE.VILLAGE, openGround, 12)
  settle('shrine', TILE.SHRINE, openGround, 12)
  settle('cave', TILE.CAVE, (x, y) => at(x, y) === TILE.DOWNS && landAround(x, y)
    && [at(x - 1, y - 1), at(x + 1, y - 1), at(x - 1, y + 1), at(x + 1, y + 1)]
      .includes(TILE.CRAGS), 10)
  settle('ruins', TILE.RUINS, (x, y) => at(x, y) === TILE.HEATH && landAround(x, y), 12)
  settle('menhir', TILE.MENHIR, openGround, 12)

  const gates = pick(
    (x, y) => at(x, y) === TILE.MEADOW && landAround(x, y),
    Math.round(PER_256.gate * area),
    14,
  )

  return { places, gates }
}
