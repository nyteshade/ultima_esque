// @ts-check

import { listenIndoors, listenOutdoors } from '../../../renderer/audio/listener.js'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld, TERRAIN_IDS } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** The made-up world the listener stands in. */
const WORLD = createRulesWorld()

/** Seeds for the drawn places and the drawn rooms. */
const SEED_PLACES = 1271
const SEED_ROOMS = 1272

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 1.5
const DRAWN = 64

/**
 * Where the rule looks around the listener for water, in tiles. Mirrors `SHORE_PROBES` in
 * listener.js, which does not export it.
 */
const SHORE_PROBES = [[4, 0], [-4, 0], [0, 4], [0, -4], [3, 3], [-3, -3], [3, -3], [-3, 3]]

/** The map is searched in steps of this, in tiles, for places one probe alone finds water from. */
const SEARCH_STEP = 0.25

/** How many such places are asked for each probe. */
const PER_PROBE = 3

/**
 * Terrain IDs asked underfoot: every terrain of the made-up world, then IDs no table
 * lists, among them names every JavaScript object carries.
 */
const TERRAINS = [...TERRAIN_IDS, 'constructor', '__proto__', 'toString', '', 'Forest', 'marsh']

/** Hours of the day: around the dawn chorus, which runs from five to eight, and the odd. */
const HOURS = [
  0, 4.999999999999999, 5, 5.000000000000001, 5.75, 6.5, 7.25, 7.999999999999999, 8, 12, 24,
  -1, NaN, Infinity,
]

/**
 * Winds, 0–1: with a tenth added, and half more in flight, the two that come to exactly
 * 1 and their neighbours, calm, a gale, and the odd.
 */
const WINDS = [0, 0.4, 0.39999999999999997, 0.9, 0.8999999999999999, 0.95, 1, -0.2, NaN]

/** Daylight, 0–1: the cold country falls silent below a half. */
const DAYS = [0, 0.49999999999999994, 0.5, 1, NaN]

/** How loud the nearest fire is; `undefined` is none told of. */
const FIRES = [undefined, 0, 0.6, 1, NaN]

/** Sides of a tile, in meters, and speeds, in tiles per second. */
const TILE_SIZES = [10, 4, 0, NaN]
const SPEEDS = [0, 0.45, 1.2, -0, NaN]

/**
 * Heights of mean sea level asked besides the made-up world's own, in tiles: a sea that
 * stands lower and one that stands higher, which move every shore, and one that is not a
 * number, which is no sea.
 */
const SEA_LEVELS = [-0.5, 0.4, 1.5, NaN]

/**
 * What the outdoor rule is asked besides the place and the sea's level, one set to a
 * place in turn: `[speed, flying, swimming, tileSize, terrain, freezing, underwater, fall,
 * wind, day, hour, fire]`.
 */
const ROUNDS = [
  [0.45, false, false, 10, 'grass', false, false, 0, 0.2, 1, 12, undefined],
  [0.9, false, false, 10, 'forest', false, false, 0.7, 0.5, 0.3, 6.5, 0.4],
  [0, true, false, 10, 'mountains', true, false, 1, 0.8, 0.2, 2, 0],
  [0.3, false, true, 10, 'water', false, true, 0.4, 0.1, 0.9, 7, 1],
  [1.2, false, false, 4, 'swamp', false, false, 0, 0, 0, 22, undefined],
  [0.6, false, false, 10, 'snow', true, false, 0.6, 0.3, 0.8, 9, 0.2],
]

/** Names of places indoors: the ones the rule knows by a word in them, and ones it does not. */
const TITLES = [
  'cottage', 'The old barracks', 'cavern', 'crypt of kings', 'Sea cavern cottage', 'tavern',
  'Cottage', 'CRYPT', '', 'smithy',
]

/** Whether the place's plan has a hearth. */
const HEARTHS = [true, false]

/** Hours of the night around when a household is abed, half past twelve to half past five. */
const NIGHT_HOURS = [0, 0.5, 1, 1.5, 3, 4.5, 5, 5.5, 12, 23.9, 24, NaN]

/**
 * @param {number} x - East, in tiles.
 * @param {number} y - South, in tiles.
 * @param {unknown[]} round - One of `ROUNDS`, or the same figures.
 * @param {number} [seaLevel] - Height of mean sea level, in tiles; the made-up world's
 *   own when left out.
 * @returns {unknown[]} The arguments of one outdoor case.
 */
const outdoors = (x, y, round, seaLevel = WORLD.manifest.seaLevel) => [x, y, seaLevel, ...round]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/audio/listener.js',
  tracked: true,
  build() {
    const world = WORLD
    const sampler = createWorldSampler(world)
    const tiles = world.manifest.widthTiles
    const sea = world.manifest.seaLevel
    const places = [...ODD_PLACES, ...placesOver(tiles, STEP, SEED_PLACES, DRAWN)]
    const wetProbes = (/** @type {number} */ x, /** @type {number} */ y) =>
      SHORE_PROBES.map(([dx, dy]) => sampler.heightAt(x + dx, y + dy) < sea)
    /** @type {number[][]} */
    const lonely = []

    // Places from which one probe alone finds water: a rule that left that probe out, or
    // looked the wrong way with it, would hear no sea there.
    for (const probe of SHORE_PROBES.keys()) {
      let found = 0

      for (let y = 0; y < tiles && found < PER_PROBE; y += SEARCH_STEP) {
        for (let x = 0; x < tiles && found < PER_PROBE; x += SEARCH_STEP) {
          const wet = wetProbes(x + 0.1, y + 0.1)

          if (wet[probe] && wet.filter(Boolean).length === 1) {
            lonely.push([x + 0.1, y + 0.1])
            found++
          }
        }
      }

      if (found < PER_PROBE) {
        throw new Error(`audio listener: probe ${probe} alone finds water from ${found} places`)
      }
    }

    // Places from which no probe finds water and one stands exactly at the sea's own
    // height: ground level with the sea is not yet the sea.
    const side = world.manifest.vertexWidth
    const perTile = world.manifest.verticesPerTile
    /** @type {number[][]} */
    const level = []

    for (let vertex = 0; vertex < side * side && level.length < PER_PROBE; vertex++) {
      const x = (vertex % side) / perTile - SHORE_PROBES[0][0]
      const y = Math.floor(vertex / side) / perTile
      const heights = SHORE_PROBES.map(([dx, dy]) => sampler.heightAt(x + dx, y + dy))

      if (heights[0] === sea && heights.every((height) => height >= sea)) {
        level.push([x, y])
      }
    }

    if (level.length < PER_PROBE) {
      throw new Error(`audio listener: ${level.length} places have a probe level with the sea`)
    }

    const [hereX, hereY] = lonely[0]
    const here = (/** @type {Record<number, unknown>} */ changes) =>
      outdoors(hereX, hereY, ROUNDS[0].map((value, index) => changes[index] ?? value))

    return {
      groups: {
        listenOutdoors: covering('listenOutdoors', table(
          (x, y, seaLevel, speed, flying, swimming, tileSize, terrain, freezing, underwater,
            fall, wind, day, hour, fire) => listenOutdoors({
            sampler,
            avatar: /** @type {any} */ ({ x, y, speed, flying, swimming }),
            tileSize,
            seaLevel,
            terrain,
            freezing,
            underwater,
            air: /** @type {any} */ ({ conditions: { fall, wind }, light: { day, hour } }),
            fire,
          }),
          [
            ...places.map(([x, y], index) => outdoors(x, y, ROUNDS[index % ROUNDS.length])),
            ...lonely.map(([x, y], index) => outdoors(x, y, ROUNDS[index % ROUNDS.length])),
            ...level.map(([x, y]) => outdoors(x, y, ROUNDS[0])),
            ...cross(places.filter((_, index) => index % 4 === 0), SEA_LEVELS).map(
              ([[x, y], seaLevel]) => outdoors(x, y, ROUNDS[0], seaLevel)),
            ...cross(TERRAINS, [false, true], DAYS, [false, true]).map(
              ([terrain, freezing, day, swimming]) =>
                here({ 4: terrain, 5: freezing, 9: day, 2: swimming })),
            ...cross(WINDS, [false, true]).map(([wind, flying]) => here({ 8: wind, 1: flying })),
            ...HOURS.map((hour) => here({ 10: hour })),
            ...cross(FIRES, [false, true]).map(([fire, underwater]) =>
              outdoors(hereX, hereY, [...ROUNDS[0].slice(0, 6), underwater,
                ...ROUNDS[0].slice(7, 11), fire])),
            ...cross(SPEEDS, TILE_SIZES).map(([speed, tileSize]) =>
              here({ 0: speed, 3: tileSize })),
            ...cross([0, 0.3, 1, NaN], [false, true]).map(([fall, freezing]) =>
              here({ 7: fall, 5: freezing })),
          ],
        ), {
          'the sea is in earshot': [60, (heard) => heard.surf === 1],
          'the sea is out of earshot': [30, (heard) => heard.surf === 0],
          'the wind is as loud as it gets': [6, (heard) => heard.wind === 1],
          'the cold country is silent after dark': [20, (heard, [, , , , , , , , freezing]) =>
            heard.life === 0 && freezing === true],
          'frogs call': [4, (heard) => heard.frogs === true],
          'no land creature is heard over the open sea': [10, (heard, [, , , , , , , terrain]) =>
            heard.life === 0 && (terrain === 'str:water' || terrain === 'str:deep_water')],
          'a lower sea is out of earshot where the world\'s own is heard': [5,
            (heard, [, , seaLevel]) => seaLevel === -0.5 && heard.surf === 0],
          'a higher sea is in earshot': [20, (heard, [, , seaLevel]) =>
            seaLevel === 1.5 && heard.surf === 1],
          'the dawn chorus is on': [8, (heard) => heard.chorus > 0 && heard.chorus < 1],
          'snow falls without a sound': [20, (heard, [, , , , , , , , freezing, , fall]) =>
            heard.rain === 0 && freezing === true && fall > 0],
          ...Object.fromEntries(['grass', 'dirt', 'sand', 'snow', 'stone', 'wood', 'water'].map(
            (surface) => [`the ground underfoot sounds of ${surface}`,
              [4, (/** @type {any} */ heard) => heard.surface === `str:${surface}`]])),
        }),
        listenIndoors: covering('listenIndoors', table(
          (outdoor, title, speed, fall, wind, day, hour, freezing, hearth) => listenIndoors(
            /** @type {any} */ ({ outdoor, title }), speed,
            /** @type {any} */ ({ conditions: { fall, wind }, light: { day, hour } }), freezing,
            hearth),
          [
            ...cross([false, true, undefined], TITLES, NIGHT_HOURS, [false, true], HEARTHS).map(
              ([outdoor, title, hour, freezing, hearth]) =>
                [outdoor, title, 1.4, 0.3, 0.6, 0.2, hour, freezing, hearth]),
            ...seeded(SEED_ROOMS, 80, (random) => [
              random() < 0.3, TITLES[Math.floor(random() * TITLES.length)],
              between(random, 0, 3), random(), random(), random(), between(random, 0, 24),
              random() < 0.4, random() < 0.7,
            ]),
            ...cross([false, true], [0, NaN, -0], [NaN, 0, 1], [false, true]).map(
              ([outdoor, speed, weather, freezing]) =>
                [outdoor, 'cottage', speed, weather, weather, weather, 3, freezing, true]),
            // Daylight either side of the half below which a frozen yard falls silent.
            ...cross(DAYS, [false, true], [false, true]).map(([day, outdoor, freezing]) =>
              [outdoor, 'yard', 1, 0.5, 0.2, day, 3, freezing, false]),
          ],
        ), {
          'snow is silent on the roof': [100, (heard, [outdoor, , , fall, , , , freezing]) =>
            heard.rain === 0 && freezing === true && fall > 0 && outdoor !== true],
          'rain is heard on the roof': [100, (heard) => heard.rain > 0 && heard.sheltered === true],
          'no rain is heard below ground': [40, (heard, [outdoor, title, , fall]) =>
            heard.rain === 0 && fall > 0 && outdoor !== true && /cavern|crypt/.test(title)],
          'a frozen yard is silent after dark': [20, (heard, [outdoor, , , , , , , freezing]) =>
            heard.life === 0 && outdoor === true && freezing === true],
          'a yard has its birds and crickets': [40, (heard) => heard.life === 0.4],
          'the place is a yard under the sky': [40, (heard) => heard.sheltered === false],
          'the fire is banked for the night': [20, (heard) => heard.fire > 0.25 && heard.fire < 0.8],
          'torches burn underground': [40, (heard) => heard.fire === 0.25],
          'a hearth burns high': [60, (heard) => heard.fire === 0.8],
          'a roofed room without a hearth has no fire': [100,
            (heard, [outdoor, title, , , , , , , hearth]) => heard.fire === 0 && outdoor !== true
              && hearth !== true && !/cavern|crypt/.test(title)],
        }),
      },
    }
  },
}
