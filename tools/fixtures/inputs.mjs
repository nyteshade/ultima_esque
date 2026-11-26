// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'

/**
 * Every combination of one value from each list, first list slowest.
 *
 * @param {...unknown[]} lists - The values each argument may take.
 * @returns {unknown[][]} One argument list per combination.
 */
export function cross(...lists) {
  return lists.reduce(
    (/** @type {unknown[][]} */ rows, list) =>
      rows.flatMap((row) => list.map((value) => [...row, value])),
    [[]],
  )
}

/**
 * Draws argument lists from a seeded generator, so the same seed always gives the same
 * inputs. There is no clock and no `Math.random` anywhere in the fixtures.
 *
 * @param {number} seed - Unsigned 32-bit seed. Use a different one per group.
 * @param {number} count - How many argument lists to draw.
 * @param {(random: () => number) => unknown[]} draw - Builds one argument list from a
 *   source of floats in `[0, 1)`.
 * @returns {unknown[][]} The argument lists.
 */
export function seeded(seed, count, draw) {
  const random = mulberry32(seed)

  return Array.from({ length: count }, () => draw(random))
}

/**
 * @param {() => number} random - Source of floats in `[0, 1)`.
 * @param {number} low - Smallest value.
 * @param {number} high - Just above the largest value.
 * @returns {number} A real number in `[low, high)`.
 */
export function between(random, low, high) {
  return low + random() * (high - low)
}

/**
 * @param {() => number} random - Source of floats in `[0, 1)`.
 * @param {number} low - Smallest value.
 * @param {number} high - Largest value.
 * @returns {number} An integer in `[low, high]`.
 */
export function integerBetween(random, low, high) {
  return low + Math.floor(random() * (high - low + 1))
}
