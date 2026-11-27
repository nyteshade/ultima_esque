// @ts-check

import { LONGEST_SIDE, placeSide } from '../../../renderer/interiors/place-side.js'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'
import { catching } from '../thrown.mjs'

/** Seed for the drawn sides, and how many are drawn. */
const SEED_SIDES = 4133
const DRAWN = 128

/**
 * What a side is called, in the words the renderer refuses one with: every name the
 * places that ask `placeSide` give it, so the refusal reads the same in both languages.
 */
const NAMES = [
  'A room\'s depth', 'A floor\'s width', 'A floor\'s depth', 'A wall\'s size along x',
  'A wall\'s size along z', 'A building\'s width', 'A building\'s depth',
  'A building\'s height', 'A paving\'s width', 'A paving\'s depth',
  'A garden plot\'s width', 'A garden plot\'s depth', 'Half a yard\'s width',
  'Half a yard\'s depth',
]

/**
 * Sides, in meters: the longest a place may have and the next double either side of it,
 * the sizes the game plans (a room 7 m deep, a town 130 m across), nothing, sides below
 * nothing, and sides far past the longest.
 */
const SIDES = [
  0, -0, 1, 7, 11, 20, 130, 999.9999999999999, 1000, 1000.0000000000001, 1001, 1e6, -1, -1000,
  -1000.0000000000001, 0.5, 3.7, 1e-300, 5e-324,
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/place-side.js',
  tracked: true,
  build() {
    return {
      constants: { LONGEST_SIDE },
      groups: {
        placeSide: table(catching(placeSide), [
          ...cross(SIDES, NAMES),
          ...EDGE_NUMBERS.map((side) => [side, 'A room\'s depth']),
          ...seeded(SEED_SIDES, DRAWN, (random) => [
            between(random, -100, 1200),
            NAMES[Math.floor(random() * NAMES.length)],
          ]),
        ]),
      },
    }
  },
}
