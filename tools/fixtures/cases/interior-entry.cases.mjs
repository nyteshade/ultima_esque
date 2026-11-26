// @ts-check

import {
  DUNGEONS, entryFor, PLANNED, readPlaceKey,
} from '../../../renderer/interiors/place-key.js'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'
import { catching } from '../thrown.mjs'

/** Seed for the drawn landmarks. */
const SEED_LANDMARKS = 3161

/**
 * Landmark models: every one that opens into a place, some that do not, and the names
 * every JavaScript object carries, which no table of places lists.
 */
const MODELS = [
  ...PLANNED, ...Object.keys(DUNGEONS), 'shrine', 'waystone', 'lighthouse', 'mill', '',
  'constructor', '__proto__', 'toString', 'Town',
]

/** The climates a settlement is built for. */
const CLIMATES = ['temperate', 'arid', 'boreal', 'cold', 'tropic']

/**
 * Where a landmark stands, in tiles: seeds are told apart by quarter tiles, so each side
 * of a quarter and of an eighth, both sides of the seam, and below zero.
 */
const PLACES = [
  [0, 0], [-0, 0], [12.5, 200.25], [12.624999999999998, 200.25], [12.625, 200.25],
  [0.125, 0.375], [-0.125, -0.375], [255.9, 255.9], [256, 256], [-3.5, 900.75],
]

/** Keys of places: as `entryFor` and doors write them, and names that are no place. */
const KEYS = [
  'sanctum', 'town', 'town@1234', 'town@1234@arid', 'village@0@tropic', 'keep@4294967295@cold',
  'citadel@7@boreal', 'hall@99', 'inn@5', 'barracks@12', 'cottage@2147483648',
  'great-hall@3', 'throne-hall@3', 'town@77@temperate', 'dungeon:cave:1234:1',
  'dungeon:crypt:0:3', 'dungeon:cave:4294967295:2', 'nowhere', '', 'Town@1', 'tavern@3@arid',
  'constructor', '__proto__@1', 'shrine', 'cave', 'dungeons:cave:1:1', 'town:1',
  // A dungeon's or a planned place's, with a part that is not what such a key holds.
  'town@abc', 'town@', 'town@1.5', 'town@-1', 'town@+1', 'town@01', 'town@1e3', 'town@ 1',
  'town@4294967296', 'town@NaN', 'town@1@swamp', 'town@1@', 'town@1@arid@more', 'town@0',
  'dungeon', 'dungeon:cave', 'dungeon:cave:1', 'dungeon:cave:1:1:1', 'dungeon:mine:1:1',
  'dungeon:cave:x:1', 'dungeon:cave:1:x', 'dungeon:cave::1', 'dungeon:cave:1:',
  'dungeon:cave:1:1.5', 'dungeon:cave:1:0', 'dungeon:constructor:1:1', 'dungeon:cave:+1:1',
  'dungeon:cave:1:01', 'dungeon:crypt:4294967296:1', 'dungeon:cave:1:1@arid', 'tavern@abc',
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/place-key.js',
  tracked: true,
  build() {
    const enter = (/** @type {string} */ model, /** @type {number} */ x,
      /** @type {number} */ y, /** @type {string | undefined} */ climate) =>
      entryFor({ model, x, y }, climate)

    return {
      planned: PLANNED.map((name) => `str:${name}`),
      groups: {
        entryFor: covering('entryFor', table(enter, [
          ...cross(MODELS, PLACES).map(([model, [x, y]]) => [model, x, y, 'arid']),
          ...cross(['town', 'village', 'cave'], CLIMATES).map(([model, climate]) =>
            [model, 41.25, 97.5, climate]),
          ['town', 41.25, 97.5, undefined],
          ...EDGE_NUMBERS.flatMap((edge) => [['keep', edge, 3, 'cold'], ['ruins', 3, edge, 'cold']]),
          ...seeded(SEED_LANDMARKS, 150, (random) => [
            MODELS[Math.floor(random() * MODELS.length)], between(random, -300, 600),
            between(random, -300, 600), CLIMATES[Math.floor(random() * CLIMATES.length)],
          ]),
        ]), {
          'a landmark opens into a dungeon': [40, (key) =>
            typeof key === 'string' && key.startsWith('str:dungeon:')],
          'a landmark opens into a settlement': [80, (key) =>
            typeof key === 'string' && key.includes('@')],
          'a shrine opens into the sanctum': [8, (key) => key === 'str:sanctum'],
          'a landmark can not be entered': [60, (key) => key === null],
        }),
        readPlaceKey: covering('readPlaceKey', table(catching(readPlaceKey), KEYS.map((key) => [key])), {
          'the key is a dungeon level': [3, (place) => 'dungeon' in place],
          'the key is a planned place': [12, (place) => 'plan' in place],
          'the key names no place': [8, (place) =>
            'throws' in place && place.message.startsWith('str:No plan')],
          'the key is malformed': [25, (place) =>
            'throws' in place && place.message.startsWith('str:The key')],
        }),
      },
    }
  },
}
