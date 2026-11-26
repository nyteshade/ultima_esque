// @ts-check

import { hashInts, mulberry32 } from '../../../shared/rng.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_HASH = 301
const SEED_SEEDS = 302

/** How many drawn argument lists `hashInts` gets, and how many drawn generator seeds. */
const DRAWN_HASHES = 128
const DRAWN_SEEDS = 24

/** `hashInts` takes any number of values; the drawn lists hold from none up to this many. */
const MAX_VALUES = 5

/** Drawn hash inputs span the signed 32-bit range and a little past it on both sides. */
const HASH_REACH = 2 ** 33

/** How many numbers to take from each `mulberry32` generator. */
const SEQUENCE_LENGTH = 16

/** Fixed `hashInts` argument lists: none, one, several, order swapped, repeated. */
const HASH_LISTS = [
  [], [0], [1], [-1], [0, 0], [0, 1], [1, 0], [1, 2, 3], [3, 2, 1], [7, 7, 7, 7],
  [255, 256, 1337], [2047, 2047, 7], [0, 0, 1337 + 101], [-5, 12, 0],
]

/** Fixed `mulberry32` seeds: zero, small, the 32-bit limits, and values that must wrap. */
const SEEDS = [0, 1, 2, 1337, 0x7fffffff, 0x80000000, 0xffffffff, 2 ** 32, 2 ** 32 + 1, -1, 1.5]

/**
 * @param {number} seed - Seed handed to `mulberry32` as it is.
 * @param {number} count - How many numbers to take.
 * @returns {number[]} The generator's first `count` numbers.
 */
function sequence(seed, count) {
  const next = mulberry32(seed)

  return Array.from({ length: count }, () => next())
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'shared/rng.mjs',
  tracked: true,
  build() {
    return {
      groups: {
        hashInts: table(hashInts, [
          ...HASH_LISTS,
          ...EDGE_NUMBERS.map((value) => [value]),
          ...EDGE_NUMBERS.map((value) => [3, value, 5]),
          ...seeded(SEED_HASH, DRAWN_HASHES, (random) => Array.from(
            { length: integerBetween(random, 0, MAX_VALUES) },
            () => integerBetween(random, -HASH_REACH, HASH_REACH),
          )),
        ]),
        mulberry32: table(sequence, [
          ...SEEDS.map((seed) => [seed, SEQUENCE_LENGTH]),
          ...seeded(SEED_SEEDS, DRAWN_SEEDS, (random) =>
            [integerBetween(random, 0, 2 ** 32 - 1), SEQUENCE_LENGTH]),
        ]),
      },
    }
  },
}
