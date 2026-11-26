// @ts-check

import { hedgesAt } from '../../../renderer/hedge-rule.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { cross, integerBetween, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn tiles, one per field they are drawn for. */
const SEED_EVERYWHERE = 901
const SEED_PATCH = 902

/** How many drawn tiles each of those adds. */
const DRAWN_EVERYWHERE = 400
const DRAWN_PATCH = 120

/** Drawn tiles over the endless field reach this far either side of zero. */
const REACH = 100000

/**
 * @param {number} from - First whole number.
 * @param {number} to - Last whole number.
 * @returns {number[]} Every whole number from the first to the last.
 */
const span = (from, to) => Array.from({ length: to - from + 1 }, (_, index) => from + index)

/**
 * A patch of farmland that lies across both zero lines, eight tiles by seven, with one
 * tile left out of the middle and one out of a corner.
 */
const PATCH = cross(span(-4, 3), span(-3, 3))
  .filter(([x, y]) => !(x === -1 && y === 0) && !(x === 3 && y === 3))

/** One row of farmland a single tile deep, so no tile in it has field to its north. */
const STRIP = cross(span(10, 17), [6])

/**
 * The fields the rule is asked about: farmland everywhere, farmland nowhere, the patch
 * and the strip. A fixture cannot hold a function, so a field is written as data and
 * the reader builds the same question from it.
 */
const FIELDS = [
  { everywhere: true, tiles: [] },
  { everywhere: false, tiles: [] },
  { everywhere: false, tiles: PATCH },
  { everywhere: false, tiles: STRIP },
]

/**
 * Tile numbers that are not plain small integers: signed zero, both sides of zero, odd
 * and even, halves (never even), the 32-bit limits where the hash wraps, past what a
 * double counts exactly, and the values that are not finite.
 */
const ODD_TILES = [
  0, -0, 1, -1, 2, -2, 3, 0.5, 2.5, 2 ** 31 - 2, 2 ** 31, -(2 ** 31), 2 ** 32, 2 ** 32 + 2,
  2 ** 53, 1e21, NaN, Infinity, -Infinity,
]

/**
 * @param {{ everywhere: boolean, tiles: unknown[][] }} field - One of `FIELDS`.
 * @returns {(tx: number, ty: number) => boolean} True for a tile of that field.
 */
const tilledIn = (field) => (tx, ty) =>
  field.everywhere || field.tiles.some(([x, y]) => x === tx && y === ty)

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/hedge-rule.js',
  tracked: true,
  build() {
    return {
      fields: encodeValue(FIELDS),
      groups: {
        hedgesAt: covering('hedgesAt', table(
          (field, tx, ty) => hedgesAt(tilledIn(FIELDS[field]), tx, ty),
          [
            ...cross([0, 1], ODD_TILES, ODD_TILES),
            ...cross([2], span(-6, 5), span(-5, 5)),
            ...cross([3], span(8, 19), span(4, 8)),
            ...seeded(SEED_EVERYWHERE, DRAWN_EVERYWHERE, (random) =>
              [0, integerBetween(random, -REACH, REACH), integerBetween(random, -REACH, REACH)]),
            ...seeded(SEED_PATCH, DRAWN_PATCH, (random) =>
              [2, integerBetween(random, -6, 5), integerBetween(random, -5, 5)]),
          ],
        ), {
          'a hedge runs along both edges': [20, (hedges) => hedges.west && hedges.north],
          'a hedge runs along the west edge only': [20, (hedges) => hedges.west && !hedges.north],
          'a hedge runs along the north edge only': [20, (hedges) => !hedges.west && hedges.north],
          'an even tile in the endless field has a gate': [20, (hedges, [field, tx, ty]) =>
            field === 0 && tx % 2 === 0 && ty % 2 === 0 && !hedges.west && !hedges.north],
          'the patch ends to the west of an even tile': [1, (hedges, [field, tx]) =>
            field === 2 && tx === -4 && hedges.north && !hedges.west],
        }),
      },
    }
  },
}
