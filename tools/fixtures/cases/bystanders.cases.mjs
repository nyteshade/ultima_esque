// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import {
  anglerOf, createBystanders, farmhandsOf, lightkeeperOf, millerOf, scarecrowOf,
} from '../../../renderer/bystanders.js'
import { meetings, settlements } from '../bystander-meetings.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { cross } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 991

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 1.5
const DRAWN = 64

/**
 * Sides of a tile, in meters: Meridian's, a smaller one, and ones no loaded world has
 * (`loadWorld` refuses them), for which the rules still answer.
 */
const TILE_SIZES = [10, 4, 0, NaN]

/** Heights of the sea, in tiles, that move the line dry ground must be above. */
const SEA_LEVELS = [0, 0.2, -0.2, NaN]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/bystanders.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const places = [...ODD_PLACES, ...placesOver(manifest.widthTiles, STEP, SEED_PLACES, DRAWN)]
    const few = places.filter((_, index) => index % 4 === 0)
    const kinds = (/** @type {string[]} */ ...list) => [
      ...places.map(([x, y]) => [list[0], x, y]),
      ...cross(list.slice(1), places.slice(14, 40)).map(([kind, place]) =>
        [kind, .../** @type {number[]} */ (place)]),
    ]
    const noFarmland = {
      ...manifest,
      terrains: manifest.terrains.map((/** @type {{ id: string }} */ terrain) =>
        ({ id: terrain.id === 'farmland' ? 'fallow' : terrain.id })),
    }
    const landmarks = settlements(manifest, sampler)
    const near = createBystanders({ ...manifest, landmarks }, sampler)
    const is = (/** @type {string} */ trade) => (/** @type {any} */ met) =>
      met.trade === `str:${trade}`

    return {
      landmarks: encodeValue(landmarks),
      groups: {
        farmhandsOf: covering('farmhandsOf', table(
          (kind, x, y) => farmhandsOf(manifest, sampler, { kind, x, y }),
          kinds('village', 'town', 'Village', ''),
        ), Object.fromEntries([0, 1, 2, 3].map((hands) =>
          [`a village sends out ${hands}`, [5, (/** @type {any[]} */ found, [kind]) =>
            kind === 'str:village' && found.length === hands]]))),
        farmhandsWithoutFarmland: table(
          (x, y) => farmhandsOf(noFarmland, sampler, { kind: 'village', x, y }),
          places.slice(14, 40),
        ),
        scarecrowOf: covering('scarecrowOf', table(
          (kind, x, y) => scarecrowOf(manifest, sampler, { kind, x, y }),
          kinds('village', 'town'),
        ), {
          'a scarecrow stands': [40, (found) => found !== null],
          'a village has too few fields': [20, (found, [kind]) =>
            found === null && kind === 'str:village'],
        }),
        anglerOf: covering('anglerOf', table(
          (tileSizeMeters, kind, x, y) =>
            anglerOf({ ...manifest, tileSizeMeters }, sampler, { kind, x, y }),
          [
            ...kinds('town', 'village', 'castle').map((args) => [TILE_SIZES[0], ...args]),
            ...cross(TILE_SIZES.slice(1), few).map(([size, place]) =>
              [size, 'town', .../** @type {number[]} */ (place)]),
          ],
        ), {
          'an angler stands on the pier': [60, (found) => found !== null],
          'there is no pier': [60, (found) => found === null],
        }),
        lightkeeperOf: covering('lightkeeperOf', table(
          (tileSizeMeters, seaLevel, kind, x, y) =>
            lightkeeperOf({ ...manifest, tileSizeMeters, seaLevel }, sampler, { kind, x, y }),
          [
            ...kinds('town', 'village').map((args) => [TILE_SIZES[0], SEA_LEVELS[0], ...args]),
            ...cross(TILE_SIZES.slice(0, 2), SEA_LEVELS.slice(1), few).map(
              ([size, seaLevel, place]) =>
                [size, seaLevel, 'town', .../** @type {number[]} */ (place)]),
            ...cross(TILE_SIZES.slice(2), few.slice(0, 30)).map(([size, place]) =>
              [size, 0, 'town', .../** @type {number[]} */ (place)]),
          ],
        ), {
          'a keeper stands by the tower': [60, (found) => found !== null],
          'a town has a pier but no keeper': [20, (found, [size, , kind, x, y]) =>
            found === null && typeof size === 'number' && typeof x === 'number'
            && anglerOf(manifest, sampler, { kind: kind.slice(4), x, y }) !== null],
        }),
        millerOf: covering('millerOf', table(
          (tileSizeMeters, seaLevel, kind, x, y) =>
            millerOf({ ...manifest, tileSizeMeters, seaLevel }, sampler, { kind, x, y }),
          [
            ...kinds('village', 'town').map((args) => [TILE_SIZES[0], SEA_LEVELS[0], ...args]),
            ...cross(SEA_LEVELS.slice(1), few).map(([seaLevel, place]) =>
              [TILE_SIZES[0], seaLevel, 'village', .../** @type {number[]} */ (place)]),
            ...cross(TILE_SIZES.slice(1), few).map(([size, place]) =>
              [size, SEA_LEVELS[0], 'village', .../** @type {number[]} */ (place)]),
          ],
        ), {
          'a miller stands by the mill': [40, (found) => found !== null],
          'a village has no miller': [40, (found, [, , kind]) =>
            found === null && kind === 'str:village'],
          'a miller stands by a mill on tiles of another size': [5, (found, [size]) =>
            found !== null && size === TILE_SIZES[1]],
        }),
        bystanders: covering('bystanders', table(near, [
          ...ODD_PLACES.map((place) => [...place, 1]),
          ...meetings(manifest, sampler, landmarks),
        ]), {
          'nobody is near': [100, (met) => met === 'undefined'],
          'someone is met from across a seam': [100, (met, [x, y]) =>
            met !== 'undefined' && (x < -1 || x > manifest.widthTiles + 1
              || y < -1 || y > manifest.heightTiles + 1)],
          'a farmhand is met': [20, is('farmhand')],
          'an angler is met': [20, is('angler')],
          'a lighthouse keeper is met': [20, is('lightkeeper')],
          'a miller is met': [20, is('miller')],
        }),
      },
    }
  },
}
