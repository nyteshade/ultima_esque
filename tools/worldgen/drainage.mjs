// @ts-check

import { hashInts } from '../../shared/rng.mjs'
import { wrapIndex } from '../../shared/wrap.mjs'

// Where the water of the land runs. Every tile of land drains to one of its eight
// neighbours, and so on down to the sea: the water finds its way by the fall of the land,
// as rain does. The way is found by flooding the land up from the sea, lowest first: each
// tile is reached from a tile already reached beside it, and that is where its water runs
// (the priority flood of Barnes, Lehman and Mulla, 2014). A hollow is not filled, as
// that would leave a level lake across which the water's way is a straight line, but cut
// through at its lowest way out (Soille's carving, 2004), as a river cuts down through
// the lip of a basin: the water of a hollow runs down to its bottom and out along the
// lowest line there is. Each tile's water is then sent on to one of its lower
// neighbours at random, by how steeply the land falls toward each (Fairfield and
// Leymarie's random eight-direction rule, 1991): always sending it down the steepest of
// eight would lay a gentle slope's river as a dead straight line at a compass angle,
// where this lays it winding about the land's true fall. How much water runs through a
// tile is the rain on every tile that drains through it.

/** The eight steps from a tile to its neighbours, with the length of each, in tiles. */
const STEPS = Object.freeze([
  [1, 0, 1], [-1, 0, 1], [0, 1, 1], [0, -1, 1],
  [1, 1, Math.SQRT2], [1, -1, Math.SQRT2], [-1, 1, Math.SQRT2], [-1, -1, Math.SQRT2],
])

/** Hashes give a 32-bit whole number; this many make one. */
const HASH_SPAN = 2 ** 32

/**
 * @typedef {object} Drainage
 * @property {Int32Array} down - The tile each tile's water runs to; -1 for the water
 *   itself and for land the flood never reached (walled in by tiles water does not
 *   cross).
 * @property {Int32Array} order - The tiles of land in the order the flood reached them,
 *   so every tile comes after the tile it drains to.
 * @property {number} reached - How many tiles of `order` were reached.
 */

/**
 * Finds where the water of every tile of land runs.
 *
 * @param {Float32Array} fall - How high each tile stands, for the water: any unit, only
 *   which is higher matters.
 * @param {(i: number) => boolean} isWater - True for a tile of sea or lake, where water
 *   ends.
 * @param {(i: number) => boolean} crosses - True for a tile of land water runs across;
 *   false for one it does not (bare crags, whose water runs off them but no river
 *   crosses).
 * @param {number} size - Map width and height, in tiles; the map wraps.
 * @param {number} seed - Seed of the random choice among a tile's lower neighbours.
 * @returns {Drainage} Where it runs.
 */
export function drainage(fall, isWater, crosses, size, seed) {
  const count = size * size
  const down = new Int32Array(count).fill(-1)
  const order = new Int32Array(count)
  const seen = new Uint8Array(count)
  // A binary heap of the tiles reached and not yet flooded from, lowest first.
  const heap = new Int32Array(count)
  let length = 0
  let reached = 0

  const less = (/** @type {number} */ a, /** @type {number} */ b) =>
    fall[heap[a]] < fall[heap[b]] || (fall[heap[a]] === fall[heap[b]] && heap[a] < heap[b])
  const swap = (/** @type {number} */ a, /** @type {number} */ b) => {
    const tile = heap[a]

    heap[a] = heap[b]
    heap[b] = tile
  }
  const push = (/** @type {number} */ tile) => {
    let at = length++

    heap[at] = tile

    while (at > 0 && less(at, (at - 1) >> 1)) {
      swap(at, (at - 1) >> 1)
      at = (at - 1) >> 1
    }
  }
  const pop = () => {
    const top = heap[0]
    let at = 0

    swap(0, --length)

    for (;;) {
      const left = at * 2 + 1
      const right = left + 1
      let least = at

      if (left < length && less(left, least)) {
        least = left
      }

      if (right < length && less(right, least)) {
        least = right
      }

      if (least === at) {
        return top
      }

      swap(at, least)
      at = least
    }
  }

  for (let i = 0; i < count; i++) {
    if (isWater(i)) {
      seen[i] = 1
      push(i)
    }
  }

  while (length > 0) {
    const here = pop()
    const x = here % size
    const y = (here - x) / size

    for (const [dx, dy] of STEPS) {
      const next = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)

      if (seen[next] || !crosses(next)) {
        continue
      }

      seen[next] = 1
      down[next] = here
      order[reached++] = next
      push(next)
    }
  }

  // Each tile's water goes on to one of the neighbours reached before it (so the water's
  // ways still lead to the sea, and never round in a ring) that stands lower than it, at
  // random by how steeply the land falls toward each; a tile in a hollow, lower than all
  // of them, keeps the way out the flood found for it.
  const rank = new Int32Array(count).fill(-1)

  for (let at = 0; at < reached; at++) {
    rank[order[at]] = at
  }

  for (let at = 0; at < reached; at++) {
    const here = order[at]
    const x = here % size
    const y = (here - x) / size
    /** @type {{ tile: number, steep: number }[]} */
    const lower = []
    let total = 0

    for (const [dx, dy, step] of STEPS) {
      const next = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)
      const earlier = isWater(next) || (rank[next] >= 0 && rank[next] < at)
      const steep = (fall[here] - fall[next]) / step

      if (earlier && steep > 0) {
        lower.push({ tile: next, steep })
        total += steep
      }
    }

    let pick = hashInts(here, seed) / HASH_SPAN * total

    for (const { tile, steep } of lower) {
      pick -= steep

      if (pick < 0) {
        down[here] = tile
        break
      }
    }
  }

  return { down, order, reached }
}

/**
 * Adds up the rain that runs through every tile: its own and that of every tile that
 * drains through it.
 *
 * @param {Drainage} drained - Where the water runs.
 * @param {(i: number) => number} rain - How much rain falls on a tile.
 * @param {number} count - How many tiles the map has.
 * @returns {Float32Array} The rain through each tile of land; on the water, all that
 *   runs into it.
 */
export function gatherRain(drained, rain, count) {
  const through = new Float32Array(count)

  // From the highest tile down: each passes what has gathered in it to the tile below.
  for (let at = drained.reached - 1; at >= 0; at--) {
    const tile = drained.order[at]

    through[tile] += rain(tile)

    if (drained.down[tile] >= 0) {
      through[drained.down[tile]] += through[tile]
    }
  }

  return through
}
