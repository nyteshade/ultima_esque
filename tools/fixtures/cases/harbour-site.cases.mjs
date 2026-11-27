// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { harbourShore, lighthouseSite, PIER_LENGTH } from '../../../renderer/harbour-site.js'
import { covering } from '../coverage.mjs'
import { cross } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn places, one per group. */
const SEED_SHORE = 961
const SEED_LIGHT = 962

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 1
const DRAWN = 128

/** Kinds of landmark that build no pier. Towns and villages do. */
const NOT_PORTS = ['castle', 'Town', '', 'waystone']

/**
 * Heights of the sea, in tiles: Meridian's, and ones that move the line a lighthouse
 * must stand above (`seaLevel + 0.03`) up and down through the made-up shores.
 */
const SEA_LEVELS = [0, 0.05, 0.2, -0.1, NaN]

/** How many compass points a pier can run out along. Mirrors the 16 in harbour-site.js. */
const TURNS = 16

/**
 * Sides of a tile, in meters: Meridian's, then a smaller and a larger one, on which the
 * same sixteen-meter pier reaches farther and less far in tiles, and two no loaded world
 * has (`loadWorld` refuses them), for which no pier is long enough to say anything.
 */
const TILE_SIZES = [10, 4, 20, 0, NaN]

/** The farthest ring of the search for a shore, in tiles. Mirrors harbour-site.js. */
const FARTHEST_REACH = 6

/** How near the farthest ring a shore must be found to count as on it, in tiles. */
const ON_THE_RING = 1e-9

/**
 * Footprints of a port, in tiles across its front and from front to back: a town's and a
 * village's true ones (`metadata/site-footprints.json`) and one with no depth, which
 * covers no ground. Each is faced every way a gate can look, and one way it cannot
 * (taken as it lies unturned).
 */
const FOOTPRINTS = [[12.38, 10.38], [7, 6], [7, 0]]
const GROUND_FACINGS = ['south', 'east', 'north', 'west', 'south-east']

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/harbour-site.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const places = [...ODD_PLACES, ...placesOver(manifest.widthTiles, STEP, SEED_SHORE, DRAWN)]
    const lit = [
      ...ODD_PLACES,
      ...placesOver(manifest.widthTiles, STEP * 2, SEED_LIGHT, DRAWN / 2),
    ]
    const turnOf = (/** @type {any} */ shore) => Math.round(shore.turn / (Math.PI * 2) * TURNS)
    const ours = manifest.tileSizeMeters

    return {
      constants: { PIER_LENGTH },
      groups: {
        harbourShore: covering('harbourShore', table(
          (tileSizeMeters, kind, x, y) => harbourShore({ tileSizeMeters }, sampler, { kind, x, y }),
          [
            ...places.map(([x, y]) => [ours, 'town', x, y]),
            ...places.filter((_, index) => index % 4 === 0).map(([x, y]) =>
              [ours, 'village', x, y]),
            ...cross(NOT_PORTS, places.slice(0, 40)).map(([kind, place]) =>
              [ours, kind, .../** @type {number[]} */ (place)]),
            ...cross(TILE_SIZES.slice(1), places.filter((_, index) => index % 2 === 0)).map(
              ([size, place]) => [size, 'town', .../** @type {number[]} */ (place)]),
          ],
        ), {
          'the sea is too far': [100, (shore) => shore === null],
          ...Object.fromEntries(Array.from({ length: TURNS }, (_, turn) =>
            [`the pier runs out along compass point ${turn}`,
              [5, (/** @type {any} */ shore) => shore !== null && turnOf(shore) === turn]])),
          'the shore is on the farthest ring of the search': [3, (shore, [, , x, y]) =>
            shore !== null
            && Math.abs(Math.hypot(shore.x - x, shore.y - y) - FARTHEST_REACH) < ON_THE_RING],
          'a pier too short in tiles finds no mooring where Meridian\'s does': [
            5, (shore, [size, kind, x, y]) => shore === null && size === TILE_SIZES[2]
              && harbourShore(manifest, sampler, { kind: kind.slice(4), x, y }) !== null],
          'a pier longer in tiles moors where Meridian\'s does not': [
            5, (shore, [size, kind, x, y]) => shore !== null && size === TILE_SIZES[1]
              && harbourShore(manifest, sampler, { kind: kind.slice(4), x, y }) === null],
        }),
        // A port at true scale: the shore is looked for from the edge of its footprint,
        // so the pier is built outside the walls.
        harbourShoreOfFootprint: covering('harbourShoreOfFootprint', table(
          (widthTiles, depthTiles, facing, x, y) => harbourShore(
            manifest, sampler, { kind: 'town', x, y, widthTiles, depthTiles, facing },
          ),
          cross(cross(FOOTPRINTS, GROUND_FACINGS), places.filter((_, index) => index % 3 === 0))
            .map(([[footprint, facing], place]) => [
              .../** @type {number[]} */ (footprint), facing,
              .../** @type {number[]} */ (place),
            ]),
        ), {
          'the sea is too far': [100, (shore) => shore === null],
          'a pier is built': [100, (shore) => shore !== null],
          'the pier is outside the footprint': [
            100, (shore, [widthTiles, depthTiles, facing, x, y]) => {
              if (shore === null || depthTiles === 0) {
                return false
              }

              const sideways = facing === 'str:east' || facing === 'str:west'
              const halfX = (sideways ? depthTiles : widthTiles) / 2
              const halfY = (sideways ? widthTiles : depthTiles) / 2

              return Math.abs(shore.x - x) > halfX + 1 || Math.abs(shore.y - y) > halfY + 1
            }],
          'a port that covers no ground finds the shore where a one-tile port does': [
            20, (shore, [, depthTiles, , x, y]) => shore !== null && depthTiles === 0
              && JSON.stringify(shore)
                === JSON.stringify(harbourShore(manifest, sampler, { kind: 'town', x, y }))],
        }),
        lighthouseSite: covering('lighthouseSite', table(
          (tileSizeMeters, seaLevel, kind, x, y) =>
            lighthouseSite({ tileSizeMeters, seaLevel }, sampler, { kind, x, y }),
          [
            ...cross(SEA_LEVELS, lit).map(([seaLevel, place]) =>
              [ours, seaLevel, 'town', .../** @type {number[]} */ (place)]),
            ...cross(['village', 'castle'], lit.slice(14, 60)).map(([kind, place]) =>
              [ours, 0, kind, .../** @type {number[]} */ (place)]),
            ...cross(TILE_SIZES.slice(1), lit).map(([size, place]) =>
              [size, 0, 'town', .../** @type {number[]} */ (place)]),
          ],
        ), {
          'a lighthouse stands': [100, (site) => site !== null],
          'the ground is too low at Meridian\'s sea level': [
            10, (site, [size, seaLevel, kind, x, y]) =>
              site === null && size === ours && seaLevel === 0 && typeof x === 'number'
              && harbourShore(manifest, sampler, { kind: kind.slice(4), x, y }) !== null],
          'a lighthouse stands on tiles of another size': [
            20, (site, [size]) => site !== null && size !== ours],
        }),
      },
    }
  },
}
