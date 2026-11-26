// @ts-check

import { mulberry32 } from '../../shared/rng.mjs'

/**
 * Draws that sit on the edges of what a rule does with a number from 0 up to but not 1:
 * the least and the greatest there can be, and each quarter with the double just below
 * it, where `Math.floor(random() * 4)` steps from one count to the next.
 */
export const EDGE_DRAWS = Object.freeze([
  0, 0.9999999999999999, 0.25, 0.24999999999999997, 0.5, 0.49999999999999994, 0.75,
  0.7499999999999999, 0.6, 0.5999999999999999,
])

/**
 * A stand-in for `Math.random` that gives out a written list of numbers, so a fixture
 * can say exactly which draws a rule was given and a reader can give the same ones.
 *
 * @param {number[]} draws - The numbers to give out, in order.
 * @returns {{ random: () => number, taken: () => number }} `random` gives the next
 *   number and throws once the list is used up; `taken` says how many have been given.
 */
export function scriptedDraws(draws) {
  let taken = 0

  return {
    random: () => {
      if (taken >= draws.length) {
        throw new Error(`a rule took more than the ${draws.length} draws its case lists`)
      }

      return draws[taken++]
    },
    taken: () => taken,
  }
}

/**
 * Lists of draws for a group of cases: seeded ones, then lists that open with each pair
 * of edge draws, given twice over so that a rule's first four draws are all edges, and
 * go on seeded.
 *
 * @param {number} seed - Unsigned 32-bit seed. Use a different one per group.
 * @param {number} lists - How many seeded lists to make.
 * @param {number} length - How many draws each list holds.
 * @returns {number[][]} The lists.
 */
export function drawLists(seed, lists, length) {
  const random = mulberry32(seed)
  const drawn = () => Array.from({ length }, () => random())
  const seeded = Array.from({ length: lists }, drawn)
  const edged = EDGE_DRAWS.flatMap((first) =>
    EDGE_DRAWS.map((second) => [first, second, first, second, ...drawn()].slice(0, length)))

  return [...seeded, ...edged]
}
