// @ts-check

import { GRID, layoutDungeon } from '../../../renderer/interiors/dungeon/layout.js'
import { covering } from '../coverage.mjs'
import { cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn dungeons. */
const SEED_DUNGEONS = 3501

/** Seeds of dungeons: small ones, and the ends of what a hash can be. */
const SEEDS = [0, 1, 2, 311, 1234, 2147483647, 2147483648, 4294967295]

/**
 * Lays out a level and reads back what a port has to match.
 *
 * @param {number} seed - The dungeon's seed.
 * @param {number} level - Level number, from 1.
 * @returns {{ open: string, rooms: object[], next: number }} The level's cells row by
 *   row, `.` for floor and `#` for rock; its rooms; and the next number its draw gives,
 *   which is where dressing the level starts from.
 */
function laidOut(seed, level) {
  const { open, rooms, rng } = layoutDungeon(seed, level)

  return { open: Array.from(open, (cell) => (cell ? '.' : '#')).join(''), rooms, next: rng() }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/dungeon/layout.js',
  tracked: true,
  build() {
    return {
      constants: { GRID },
      groups: {
        layoutDungeon: covering('layoutDungeon', table(laidOut, [
          ...cross(SEEDS, [1, 2, 3]),
          // Deeper than any dungeon goes: more rooms are wanted than the grid has room for.
          ...cross([5, 77], [9, 40]),
          ...seeded(SEED_DUNGEONS, 40, (random) =>
            [Math.floor(random() * 4294967296), 1 + Math.floor(random() * 3)]),
        ]), {
          'a first level has its seven rooms': [10, (result, [, level]) =>
            level === 1 && result.rooms.length === 7],
          'a level has fewer rooms than it wanted': [2, (result, [, level]) =>
            result.rooms.length < 6 + level],
        }),
      },
    }
  },
}
