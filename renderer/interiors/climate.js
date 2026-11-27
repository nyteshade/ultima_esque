// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rules can be tested there.
import { own } from '../../shared/own.mjs'
import { terrainIdAt } from '../terrain-id-at.js'

/**
 * @typedef {'temperate' | 'arid' | 'boreal' | 'cold' | 'tropic'} Climate
 */

/**
 * Every climate a settlement can be built for, as a place's key names it: temperate
 * country, and each climate `REGIONAL` has a style for.
 *
 * @type {readonly Climate[]}
 */
export const CLIMATES = Object.freeze(['temperate', 'arid', 'boreal', 'cold', 'tropic'])

/**
 * @typedef {object} RegionalStyle
 * @property {string[]} walls - Wall colors houses are built in.
 * @property {string[]} roofs - Roof colors.
 * @property {boolean} timber - True where houses are built of planks instead of stone.
 * @property {boolean} flat - True where roofs are nearly flat.
 * @property {string} ground - Color of the open ground.
 * @property {boolean} bare - True where no grass grows between the houses.
 * @property {boolean} trees - True where trees grow in the streets.
 */

/** Which climate each kind of surrounding country gives a settlement. */
const BY_TERRAIN = /** @type {Record<string, Climate>} */ ({
  desert: 'arid',
  savanna: 'arid',
  snow: 'cold',
  tundra: 'boreal',
  taiga: 'boreal',
  jungle: 'tropic',
})

/**
 * Country that says nothing about the climate: water, which is the same everywhere, and
 * the roads and fields a settlement makes for itself.
 */
const NO_SAY = new Set([
  'water', 'deep_water', 'shallows', 'river', 'road', 'bridge', 'farmland', 'yard',
])

/**
 * A settlement's own ground, which is looked past: it says where the settlement is, not
 * what country it is in.
 */
const OWN_GROUND = 'yard'

/**
 * How many times as far out the look goes along one line before giving up, when what it
 * finds is the settlement's own ground: three, which from the ring's 3 tiles is 9, past
 * the wall of the largest place there is (a citadel, 6.9 tiles from middle to wall).
 */
const MOST_LOOKS = 3

/**
 * How settlements are built in each climate. Temperate country has none listed here,
 * because there a settlement picks a style of its own.
 *
 * @type {Record<string, RegionalStyle>}
 */
export const REGIONAL = {
  arid: {
    walls: ['#dcc592', '#d2b983', '#e4d0a2'],
    roofs: ['#c9ae7a', '#bfa26e', '#d4bb8a'],
    timber: false,
    flat: true,
    ground: '#d2ba78',
    bare: true,
    trees: false,
  },
  boreal: {
    walls: ['#7a5c3e', '#6e5238', '#86684a'],
    roofs: ['#4a4038', '#55493c', '#3f3a34'],
    timber: true,
    flat: false,
    ground: '#6f8a52',
    bare: false,
    trees: true,
  },
  cold: {
    walls: ['#8a6a48', '#7a5c3e', '#96764f'],
    roofs: ['#e9eef0', '#dfe6e9', '#f2f5f6'],
    timber: true,
    flat: false,
    ground: '#dde4e6',
    bare: true,
    trees: true,
  },
  tropic: {
    walls: ['#9a7a4e', '#8a6c44', '#a88856'],
    roofs: ['#b89a52', '#a88a48', '#c2a45c'],
    timber: true,
    flat: false,
    ground: '#5f9440',
    bare: false,
    trees: true,
  },
}

/**
 * Works out what climate a settlement stands in from the country around it.
 *
 * @param {string[]} around - IDs of the terrain at points around the settlement.
 * @returns {Climate} The climate most of those points share, leaving out water, roads
 *   and fields, or `temperate` if nothing else is left.
 */
export function climateOf(around) {
  /** @type {Record<string, number>} */
  const votes = {}

  for (const terrain of around) {
    if (NO_SAY.has(terrain)) {
      continue
    }

    const climate = own(BY_TERRAIN, terrain) ?? 'temperate'

    votes[climate] = (votes[climate] ?? 0) + 1
  }

  return /** @type {Climate} */ (
    Object.entries(votes).sort((a, b) => b[1] - a[1])[0]?.[0] ?? 'temperate'
  )
}

/** Where to look around a settlement, in tiles, to learn what country it stands in. */
const RING = [[3, 0], [-3, 0], [0, 3], [0, -3], [2.5, 2.5], [-2.5, -2.5], [2.5, -2.5], [-2.5, 2.5]]

/**
 * Works out what climate a point on the map stands in.
 *
 * @param {any} manifest - The world manifest, for its terrain list.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {number} x - The point, in tiles.
 * @param {number} y - The point, in tiles.
 * @returns {Climate} The climate of the country around it.
 * @throws {RangeError} When there is no terrain to read at one of the places looked at:
 *   a coordinate is not a finite number, or the grid names a terrain the manifest does
 *   not list.
 */
export function climateAround(manifest, sampler, x, y) {
  return climateOf(RING.map(([dx, dy]) => {
    let terrain = OWN_GROUND

    for (let look = 1; look <= MOST_LOOKS && terrain === OWN_GROUND; look++) {
      terrain = terrainIdAt(manifest, sampler, x + dx * look, y + dy * look)
    }

    return terrain
  }))
}
