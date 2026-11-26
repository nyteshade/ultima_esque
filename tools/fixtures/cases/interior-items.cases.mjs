// @ts-check

import * as THREE from 'three'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { fakeDocument } from '../fake-canvas.mjs'
import { between, seeded } from '../inputs.mjs'
import { itemFacts } from '../plan-facts.mjs'
import { FACING } from '../../../renderer/interiors/wall-spot.js'

/** Seeds for the drawn places and buildings. */
const SEED_PLACES = 3301
const SEED_BUILDINGS = 3302

/** Two places every builder is tried at, in meters. */
const SPOTS = [[0, 0], [-3.5, 7.25]]

/**
 * What each builder is called with after its place: with nothing, so every default
 * stands, and with each further argument given.
 *
 * @type {Record<string, unknown[][]>}
 */
const FURNITURE = {
  altar: [[], ['#ffd67a']],
  banner: [[], ['#b8973e']],
  barrel: [[]],
  bed: [[], ['#5a5f66']],
  bench: [[], [0.5], [2.4]],
  bones: [[]],
  boulder: [[], [0.7]],
  brazier: [[]],
  candle: [[], [1.0]],
  cat: [[], ['#b8743a']],
  chest: [[]],
  counter: [[], [5.5]],
  crate: [[], [0.55]],
  hearth: [[], [2.2]],
  mushrooms: [[], ['#ff9a4a']],
  pillar: [[], [8], [5.5, 0.3], [undefined, 0.5]],
  rack: [[]],
  rug: [[3, 9], [2.2, 3.6, '#3f6f7a']],
  stalagmite: [[], [2.5]],
  stool: [[]],
  table: [[], [1.6], [1.2, 4.5], [undefined, 2]],
  tableware: [[], [true], [false, 1.07], [undefined, 0.5]],
  throne: [[], ['#2f4f6a']],
  tomb: [[]],
  person: [
    [0], [Math.PI, { tunic: '#6a6f76', hose: '#4a4f56', cloak: '#6a2f3f' }],
    [0.2, {}, 0.52, { hours: [16.5, 0.5] }],
    [-0.6, { hat: 'cap', skirt: true, girth: 1.2, height: 0.9, hair: '#4a3324', skin: '#c68a62' },
      undefined, { trade: 'guard', bed: { x: -5.6, z: 0 } }],
    [1.6, undefined, 1.0, { trade: 'lord', hours: [9, 1], bed: { x: 2, z: -3 } }],
  ],
}

/** The same for the things an open-air place is built from. */
const YARD = {
  cart: [[], [2.5]],
  fence: [[], [12]],
  fountain: [[]],
  haystack: [[]],
  hedge: [[14, 1.2], [1.2, 11.2]],
  lamp: [[]],
  paving: [[9, 72], [26, 22, '#bdb39a']],
  plot: [[7, 5]],
  seat: [[], [true], [false]],
  stall: [[], ['#3f6f8a']],
  statue: [[]],
  tree: [[], [8], [6.5, 0.18], [undefined, 0.9]],
  washing: [[], [4]],
  well: [[]],
  woodpile: [[]],
}

/** Ways a wall can face: the four the game uses, and two it does not. */
const TURNS = [FACING.south, FACING.east, FACING.north, FACING.west, 0.3, -2]

/** What buildings are like: with a door and without, flat-roofed, timbered, signed. */
const LOOKS = [
  undefined,
  {},
  { to: 'cottage', label: 'house', wall: '#d8cdb4', roof: '#9c4a34', timber: false, flat: false },
  { to: 'inn', label: 'inn', roof: '#8a3f2e', flat: true, sign: '#6a2f3f' },
  { to: 'great-hall' },
  { label: 'stables', wall: '#8a6a42', roof: '#5d4630', timber: true },
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/furniture.js',
  tracked: true,
  async build() {
    const fake = fakeDocument()
    const builders = /** @type {Record<string, (...args: any[]) => any>} */ ({
      ...await import('../../../renderer/interiors/furniture.js'),
      ...await import('../../../renderer/interiors/yard-items.js'),
    })

    fake.remove()

    /**
     * @param {any} item - An item.
     * @returns {string[]} Every color its parts are painted, as `#rrggbb`, each once: the
     *   only place a color the plan chose, or left to the builder, can be read back.
     */
    const paint = (item) => [...new Set(item.parts.map((/** @type {any} */ part) => {
      const color = part.getAttribute('color')

      return `#${new THREE.Color(color.getX(0), color.getY(0), color.getZ(0)).getHexString()}`
    }))]
    /**
     * @param {string} kind - The builder's name.
     * @param {unknown[]} args - What to call it with.
     * @returns {import('../table.mjs').FixtureCase} The call, with the colors of what it
     *   made, and the facts of what it made.
     */
    const built = (kind, args) => {
      const item = builders[kind](...args)

      return {
        args: /** @type {unknown[]} */ (encodeValue([kind, args, paint(item)])),
        result: encodeValue(itemFacts(item).facts),
      }
    }
    const spots = [
      ...SPOTS,
      ...seeded(SEED_PLACES, 3, (random) => [between(random, -60, 60), between(random, -50, 50)]),
    ]
    const placed = Object.entries({ ...FURNITURE, ...YARD }).flatMap(([kind, calls]) =>
      calls.flatMap((rest) => spots.map((spot) => built(kind, [...spot, ...rest]))))
    const kinds = new Set(placed.map((entry) => /** @type {string} */ (entry.args[0])))

    if (kinds.size + 3 !== Object.keys(builders).length) {
      throw new Error(`interior items: ${kinds.size + 3} builders are covered, and there are `
        + `${Object.keys(builders).length}`)
    }

    return {
      groups: {
        placed,
        // Against a wall: where these are is a sine and a cosine of the wall's facing.
        onWalls: covering('onWalls', TURNS.flatMap((turn) => spots.flatMap(([x, z]) => [
          built('sconce', [x, z, turn]),
          built('sconce', [x, z, turn, false]),
          built('shelves', [x, z, turn]),
        ])), {
          'a torch casts no light': [20, (facts) => facts.kind === 'str:sconce' && !facts.light],
          'shelves stand along x': [10, (facts) => facts.collider?.hw === 0.75],
          'shelves stand along z': [10, (facts) => facts.collider?.hd === 0.75],
        }),
        buildings: covering('buildings', [
          ...LOOKS.flatMap((look) => [
            built('building', [0, -36, 22, 11, 6, look]),
            built('building', [23, 4, 12, 12, 4, look]),
            built('building', [-4.05, 12.35, 5, 9, 3.3, look]),
          ]),
          ...seeded(SEED_BUILDINGS, 120, (random) => [
            between(random, -55, 55), between(random, -45, 45), between(random, 4, 26),
            between(random, 5, 20), between(random, 3, 12),
            LOOKS[Math.floor(random() * LOOKS.length)],
          ]).map((args) => built('building', args)),
        ], {
          'a building has a lean-to on its east side': [8, (facts, [, [x]]) => facts.collider.x > x],
          'a building has a lean-to on its west side': [8, (facts, [, [x]]) => facts.collider.x < x],
          'a building has no lean-to': [40, (facts, [, [x]]) => facts.collider.x === x],
          'a building has a door': [40, (facts) => Boolean(facts.door)],
          'a building can not be entered': [30, (facts) => !facts.door],
        }),
      },
    }
  },
}
