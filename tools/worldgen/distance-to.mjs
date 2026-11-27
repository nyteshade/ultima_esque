// @ts-check

import { wrapIndex } from '../../shared/wrap.mjs'

/** The eight steps from a tile to its neighbours, with the length of each, in tiles. */
const STEPS = Object.freeze([
  [1, 0, 1], [-1, 0, 1], [0, 1, 1], [0, -1, 1],
  [1, 1, Math.SQRT2], [1, -1, Math.SQRT2], [-1, 1, Math.SQRT2], [-1, -1, Math.SQRT2],
])

/**
 * Measures how far every tile is from the nearest marked tile, walking the eight ways
 * over the wrapping map, out to a reach. A walk of straight and diagonal steps is never
 * shorter than the straight line and at most 8% longer, so a tile it finds within a
 * distance is within it.
 *
 * @param {(i: number) => boolean} marked - Asked of each tile's index.
 * @param {number} size - Map width and height, in tiles.
 * @param {number} reach - How far to measure, in tiles; farther tiles are `Infinity`.
 * @param {(i: number) => boolean} [passable] - Asked of a tile before the walk enters
 *   it; by default every tile is.
 * @returns {Float32Array} Distance from each tile to the nearest marked one, in tiles.
 */
export function distanceTo(marked, size, reach, passable = () => true) {
  const distance = new Float32Array(size * size).fill(Infinity)
  // A binary heap of tile indices, each with the distance it was queued at: a tile's
  // distance can fall after it is queued, and the heap is ordered by what it was then.
  const heap = new Int32Array(size * size * STEPS.length)
  const keys = new Float32Array(size * size * STEPS.length)
  let length = 0

  const swap = (/** @type {number} */ a, /** @type {number} */ b) => {
    const tile = heap[a]
    const key = keys[a]

    heap[a] = heap[b]
    keys[a] = keys[b]
    heap[b] = tile
    keys[b] = key
  }

  const push = (/** @type {number} */ tile) => {
    let at = length++

    heap[at] = tile
    keys[at] = distance[tile]

    while (at > 0 && keys[(at - 1) >> 1] > keys[at]) {
      swap(at, (at - 1) >> 1)
      at = (at - 1) >> 1
    }
  }

  const pop = () => {
    const top = heap[0]
    let at = 0

    length--
    swap(0, length)

    for (;;) {
      const left = at * 2 + 1
      const right = left + 1
      let least = at

      if (left < length && keys[left] < keys[least]) {
        least = left
      }

      if (right < length && keys[right] < keys[least]) {
        least = right
      }

      if (least === at) {
        break
      }

      swap(at, least)
      at = least
    }

    return top
  }

  for (let i = 0; i < size * size; i++) {
    if (marked(i)) {
      distance[i] = 0
      push(i)
    }
  }

  // A tile is queued at most once from each of its eight neighbours, which the heap
  // has room for; a tile is passed over when it comes out again.
  const done = new Uint8Array(size * size)

  while (length > 0) {
    const here = pop()

    if (done[here]) {
      continue
    }

    done[here] = 1

    const x = here % size
    const y = (here - x) / size

    for (const [dx, dy, step] of STEPS) {
      const next = wrapIndex(y + dy, size) * size + wrapIndex(x + dx, size)
      const far = distance[here] + step

      if (far < distance[next] && far <= reach && !done[next] && passable(next)) {
        distance[next] = far

        push(next)
      }
    }
  }

  return distance
}
