// @ts-check

import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { fakeDocument } from '../fake-canvas.mjs'
import { cross } from '../inputs.mjs'
import { itemFacts } from '../plan-facts.mjs'

/** How many places along each side of a level are asked about. */
const SAMPLES = 55

/** How far across the places asked about reach, in meters: a little past the level. */
const ACROSS = 112

/** Seeds of the dungeons planned. */
const SEEDS = [0, 7, 1234, 2147483648, 4294967295]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/dungeon/level-plan.js',
  tracked: true,
  async build() {
    const fake = fakeDocument()
    const {
      CELL, cellToMeters, DEPTH, metersToCell, planLevel, WALL_HEIGHT,
    } = await import('../../../renderer/interiors/dungeon/level-plan.js')

    fake.remove()

    /**
     * @param {(x: number, z: number) => unknown} ask - What to ask of each place.
     * @returns {unknown[]} The answers, row by row from negative z. Place `i` of a row
     *   is at `(i / (SAMPLES - 1) - 0.5) * ACROSS`, and rows likewise along z.
     */
    const over = (ask) => {
      const answers = []

      for (let j = 0; j < SAMPLES; j++) {
        for (let i = 0; i < SAMPLES; i++) {
          answers.push(ask((i / (SAMPLES - 1) - 0.5) * ACROSS, (j / (SAMPLES - 1) - 0.5) * ACROSS))
        }
      }

      return answers
    }
    const levels = cross(['cave', 'crypt'], SEEDS, [1, 2, 3]).map(([style, seed, level]) => {
      const plan = planLevel(
        /** @type {'cave' | 'crypt'} */ (style),
        /** @type {number} */ (seed),
        /** @type {number} */ (level),
      )
      const items = plan.items.map(itemFacts)

      return {
        args: /** @type {unknown[]} */ (
          encodeValue([style, seed, level, items.map((item) => item.call)])
        ),
        result: encodeValue({
          title: plan.title,
          look: {
            name: plan.look.name, wall: plan.look.wall, floor: plan.look.floor,
            masonry: plan.look.masonry,
          },
          walls: plan.walls.map(({ x, z }) => [x, z]),
          flags: plan.flags.map(({ x, z, worn }) => [x, z, worn]),
          wayIn: plan.wayIn,
          wayDown: plan.wayDown,
          doors: plan.doors,
          steps: plan.steps,
          pit: plan.pit,
          items: items.map((item) => item.facts),
          pools: plan.pools,
          lights: plan.lights,
          daylight: plan.daylight,
          spawn: plan.spawn,
          dens: plan.dens,
          verminSeed: plan.verminSeed,
          blocked: over((x, z) => (plan.blocked(x, z) ? '#' : '.')).join(''),
          clearance: over((x, z) => (plan.clearanceAt(x, z) > 1 ? '^' : '_')).join(''),
        }),
      }
    })

    return {
      constants: { CELL, WALL_HEIGHT, DEPTH },
      samples: SAMPLES,
      across: ACROSS,
      groups: {
        cells: [-3, 0, 1, 12.5, 13, 13.5, 26, 27, 40, NaN].map((cell) => ({
          args: [encodeValue(cell)],
          result: encodeValue([cellToMeters(cell), metersToCell(cellToMeters(cell)),
            metersToCell(cell * 1.7 - 20)]),
        })),
        levels: covering('levels', levels, {
          'a level has a way down': [15, (result) => result.doors.length === 2],
          'the deepest level has a chest': [8, (result) =>
            result.items[0]?.kind === 'str:chest' && !result.pit],
          'a cave has pools and no flagstones': [12, (result) =>
            result.pools.length > 0 && result.flags.length === 0],
          'a crypt has flagstones and no pools': [12, (result) =>
            result.pools.length === 0 && result.flags.length > 100],
          'a level has more flames than cast light': [1, (result) =>
            result.lights.length === 7],
          'a level has a torch that casts no light': [10, (result) => result.items.some((
            /** @type {any} */ item) => item.kind === 'str:sconce' && !item.light)],
          'the avatar can stand where it appears': [30, (result) => result.blocked.includes('.')],
        }),
      },
    }
  },
}
