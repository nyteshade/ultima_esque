// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { climateAround, climateOf, REGIONAL } from '../../../renderer/interiors/climate.js'
import { covering } from '../coverage.mjs'
import { integerBetween, seeded } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld, TERRAIN_IDS } from '../rules-world.mjs'
import { table } from '../table.mjs'
import { catching } from '../thrown.mjs'

/** Seeds for the drawn inputs, one per group. */
const SEED_LISTS = 951
const SEED_PLACES = 952

/** How many drawn terrain lists there are, and the most terrains in one. */
const DRAWN_LISTS = 300
const LONGEST = 12

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 1
const DRAWN_PLACES = 96

/** Where `climateAround` first looks, in tiles. Mirrors `RING` in climate.js. */
const RING_TILES = [
  [3, 0], [-3, 0], [0, 3], [0, -3], [2.5, 2.5], [-2.5, -2.5], [2.5, -2.5], [-2.5, 2.5],
]

/** Every climate the rule can answer. Temperate has no regional style. */
const CLIMATES = ['temperate', 'arid', 'boreal', 'cold', 'tropic']

/**
 * Terrain lists chosen by hand: nothing, only country that has no say, a tie in each
 * order (the first climate met wins), a tie among three, a lead of one, country no
 * catalog lists, a majority of terrain with no say, and country called by a climate's
 * own name.
 */
const LISTS = [
  [], ['water'], ['water', 'deep_water', 'shallows', 'river', 'road', 'bridge', 'farmland'],
  ['desert', 'snow'], ['snow', 'desert'], ['grass', 'desert', 'desert', 'grass'],
  ['desert', 'grass', 'grass', 'desert'], ['jungle', 'taiga', 'snow'], ['snow', 'taiga', 'jungle'],
  ['taiga', 'jungle', 'snow', 'jungle', 'taiga', 'snow'], ['tundra', 'taiga', 'snow', 'snow'],
  ['savanna', 'desert', 'forest', 'forest'], ['moor'], ['moor', 'jungle', 'jungle'],
  ['water', 'water', 'water', 'water', 'jungle'], ['farmland', 'road', 'snow', 'grass', 'snow'],
  ['Desert', 'desert '], ['temperate', 'arid', 'arid'],
]

/**
 * Country called by a name every JavaScript object carries. `climateOf` once looked a
 * terrain up in a plain object and found that instead of a climate; such country is
 * unknown country like any other, and counts as temperate.
 */
const INHERITED = [
  'constructor', 'toString', 'valueOf', 'toLocaleString', 'hasOwnProperty', 'isPrototypeOf',
  'propertyIsEnumerable', '__proto__', '__defineGetter__', '__defineSetter__',
  '__lookupGetter__', '__lookupSetter__',
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/climate.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world

    return {
      groups: {
        climateOf: table(climateOf, [
          ...LISTS.map((list) => [list]),
          ...INHERITED.flatMap((name) => [[[name]], [[name, name, 'desert']], [['snow', name]]]),
          ...TERRAIN_IDS.map((id) => [[id]]),
          ...seeded(SEED_LISTS, DRAWN_LISTS, (random) => [Array.from(
            { length: integerBetween(random, 0, LONGEST) },
            () => TERRAIN_IDS[integerBetween(random, 0, TERRAIN_IDS.length - 1)],
          )]),
        ]),
        climateAround: covering('climateAround', table(
          catching((x, y) => climateAround(manifest, sampler, x, y)),
          [...ODD_PLACES, ...placesOver(manifest.widthTiles, STEP, SEED_PLACES, DRAWN_PLACES)],
        ), {
          ...Object.fromEntries(CLIMATES.map((climate) => [
            `the country is ${climate}`,
            [8, (/** @type {any} */ found) => found === `str:${climate}`],
          ])),
          'there is no terrain to read': [4, (found) => found.throws === 'str:RangeError'],
        }),
        // A settlement's own ground is looked past. The made-up world has no yard, so
        // each of its terrains in turn is called one: wherever the ring falls on it, the
        // look goes on along the same line.
        climateAroundYard: covering('climateAroundYard', table(
          catching((yard, x, y) => climateAround(
            {
              ...manifest,
              terrains: manifest.terrains.map(
                (/** @type {any} */ terrain, /** @type {number} */ at) =>
                  (at === yard ? { ...terrain, id: 'yard' } : terrain),
              ),
            },
            sampler, x, y,
          )),
          manifest.terrains.flatMap((/** @type {any} */ _terrain, /** @type {number} */ yard) =>
            placesOver(manifest.widthTiles, STEP * 3, SEED_PLACES + 1 + yard, 24)
              .map(([x, y]) => [yard, x, y])),
        ), {
          'looking past its own ground gives another climate than not looking would': [
            20, (found, [yard, x, y]) => typeof found === 'string' && found !== `str:${
              climateOf(RING_TILES.map(([dx, dy]) => {
                const id = manifest.terrains[sampler.terrainAt(x + dx, y + dy) ?? 0].id

                return manifest.terrains[yard].id === id ? 'yard' : id
              }))}`],
          ...Object.fromEntries(CLIMATES.map((climate) => [
            `the country is ${climate}`,
            [8, (/** @type {any} */ found) => found === `str:${climate}`],
          ])),
        }),
        regional: table((climate) => REGIONAL[climate], CLIMATES.map((climate) => [climate])),
      },
    }
  },
}
