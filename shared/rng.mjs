// @ts-check

/**
 * Mixes any number of integers into one unsigned 32-bit hash.
 *
 * @param {...number} values - Integers to mix. Order matters.
 * @returns {number} An unsigned 32-bit integer.
 */
export function hashInts(...values) {
  let h = 0x9e3779b9

  for (const value of values) {
    h = Math.imul(h ^ (value | 0), 0x85ebca6b)
    h ^= h >>> 13
    h = Math.imul(h, 0xc2b2ae35)
    h ^= h >>> 16
  }

  return h >>> 0
}

/**
 * Creates a small, fast, seedable random number generator (mulberry32).
 *
 * @param {number} seed - An unsigned 32-bit seed.
 * @returns {() => number} A function returning a float in `[0, 1)`.
 */
export function mulberry32(seed) {
  let state = seed >>> 0

  return () => {
    state = (state + 0x6d2b79f5) >>> 0

    let t = state

    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)

    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}
