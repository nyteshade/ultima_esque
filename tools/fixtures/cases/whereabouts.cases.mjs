// @ts-check

import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { ICE_FROM, seaIceAt } from '../../../renderer/sea-ice.js'
// The snow line the fixture asks just under, on and just over is the rule's own.
import {
  SNOW_LINE_AT_EQUATOR, SNOW_LINE_FALLS_FROM, snowLine, whereabouts,
} from '../../../renderer/whereabouts.js'
import { covering } from '../coverage.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'
import { catching } from '../thrown.mjs'

/** Seeds for the drawn places: anywhere, and near the poles where the sea freezes. */
const SEED_PLACES = 981
const SEED_POLAR = 982

/** Distance between lattice places, in tiles, and how many drawn places are added. */
const STEP = 2
const DRAWN = 64
const DRAWN_POLAR = 100

/** Drawn polar places lie within this many tiles of the map's top and bottom edges. */
const POLAR_TILES = 2.4

/**
 * The polar sea is searched in steps of this, in tiles, for the edges of floes: places
 * where the ice covers between `FLOE_EDGE[0]` and `FLOE_EDGE[1]` of the water, either
 * side of the half at which it bears weight. At most `FLOE_EDGES` of them are asked.
 */
const FLOE_SEARCH_STEP = 0.05
const FLOE_EDGE = [0.35, 0.65]
const FLOE_EDGES = 80

/**
 * Places that are refused, whose other coordinate is a number JavaScript writes its own
 * way: with an exponent from 1e21 up and below 1e-6, and negative zero without its sign.
 * The refusal names both coordinates.
 */
const REFUSED_PLACES = [
  [NaN, 1e21], [1e-7, NaN], [Infinity, -0], [-0, -Infinity], [-Infinity, 1.5e-7],
  [NaN, -1234567890123456800000], [0.1 + 0.2, Infinity], [NaN, NaN],
]

/** One part in this is the step from a double to the next one up. */
const NEXT_UP = 1 + 2 ** -52

/**
 * How far above the snow line at the equator the highest altitude asked stands, in
 * meters: over the line at every latitude, so the height alone makes it freeze wherever
 * the ground and the latitude do not.
 */
const OVER_THE_LINE = 20

/**
 * Altitudes asked at every place, in meters: below ground, high, higher (over the line
 * toward the poles), over the line everywhere, not a number.
 */
const ALTITUDES = [-10, 60, 200, SNOW_LINE_AT_EQUATOR + OVER_THE_LINE, NaN]

/**
 * Other worlds over the same grids, as `[tileSizeMeters, seaLevel]`: a smaller tile,
 * which moves the floes, and seas high and low enough to flood and to drain the shores.
 * The last three no loaded world has (`loadWorld` refuses a tile of no size and a sea
 * level that is not a number); the rule is a plain function of numbers and still answers.
 */
const OTHER_WORLDS = [[4, 0], [10, 0.5], [10, -0.5], [10, NaN], [NaN, 0], [0, 0]]

/**
 * Positions down the 24-tile map where latitude is `ICE_FROM` (0.86), beyond which it
 * always snows (1.68 and 22.32), with a neighbour either side, the equator and both poles.
 */
const POLAR_ROWS = [0, 1.67, 1.68, 1.69, 12, 22.31, 22.32, 22.33, 24, -1.68, 25.69]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/whereabouts.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const tiles = manifest.heightTiles
    const places = [
      ...ODD_PLACES,
      ...placesOver(tiles, STEP, SEED_PLACES, DRAWN),
      ...cross([3.3, 11.6, 20.2], POLAR_ROWS),
      ...seeded(SEED_POLAR, DRAWN_POLAR, (random) => [
        between(random, 0, tiles),
        (random() < 0.5 ? 0 : tiles) + between(random, -POLAR_TILES, POLAR_TILES),
      ]),
    ]
    const iceAt = (/** @type {number} */ x, /** @type {number} */ y) =>
      seaIceAt(x * manifest.tileSizeMeters, y * manifest.tileSizeMeters,
        tiles * manifest.tileSizeMeters, tiles * manifest.tileSizeMeters)
    const floeEdges = []

    // Counted by whole steps: adding the step to a running position drifts, and whether
    // the last one fell inside the search would then turn on the drift.
    for (let row = 0; row < Math.round(2 * POLAR_TILES / FLOE_SEARCH_STEP); row++) {
      for (let column = 0; column < Math.round(tiles / FLOE_SEARCH_STEP); column++) {
        const x = column * FLOE_SEARCH_STEP
        const y = -POLAR_TILES + row * FLOE_SEARCH_STEP
        const ice = iceAt(x, y)
        const sea = sampler.heightAt(x, y) < manifest.seaLevel

        if (sea && ice > FLOE_EDGE[0] && ice < FLOE_EDGE[1]) {
          floeEdges.push([x, y])
        }
      }
    }

    const every = Math.ceil(floeEdges.length / FLOE_EDGES)
    const there = catching((tileSizeMeters, seaLevel, x, y, altitude) =>
      whereabouts({ ...manifest, tileSizeMeters, seaLevel }, sampler, x, y, altitude))
    const ours = [manifest.tileSizeMeters, manifest.seaLevel]
    const snowLines = places.filter((_, index) => index % 2 === 0).flatMap(([x, y]) => {
      const { latitude } = /** @type {any} */ (there(...ours, x, y, 0))
      const line = snowLine(latitude, manifest.seaLevel * manifest.tileSizeMeters)

      return Number.isFinite(line)
        ? [[...ours, x, y, line / NEXT_UP], [...ours, x, y, line], [...ours, x, y, line * NEXT_UP]]
        : []
    })

    return {
      groups: {
        whereabouts: covering('whereabouts', table(there, [
          ...cross(places, ALTITUDES).map(([place, altitude]) =>
            [...ours, .../** @type {number[]} */ (place), altitude]),
          ...snowLines,
          ...floeEdges.filter((_, index) => index % every === 0).map((place) =>
            [...ours, ...place, 0]),
          ...REFUSED_PLACES.map((place) => [...ours, ...place, 0]),
          ...cross(OTHER_WORLDS, places.filter((_, index) => index % 6 === 0)).map(
            ([other, place]) =>
              [.../** @type {number[]} */ (other), .../** @type {number[]} */ (place), 0]),
        ]), {
          'the avatar stands on sea ice': [40, (found) => found.onIce === true],
          'the ice is thin and just bears': [10, (found, [size, sea, x, y]) =>
            found.onIce === true && size === ours[0] && sea === ours[1]
            && iceAt(x, y) < FLOE_EDGE[1]],
          'the ice is thin and just gives way': [10, (found, [size, sea, x, y]) =>
            found.onIce === false && size === ours[0] && sea === ours[1]
            && sampler.heightAt(x, y) < sea && iceAt(x, y) > FLOE_EDGE[0]],
          'the sea is open': [40, (found) => found.onIce === false && found.terrain === 'str:water'],
          'only the height makes it freeze': [40, (found, [, , , , altitude]) =>
            found.freezing === true && found.latitude <= ICE_FROM && Number.isFinite(altitude)
            && !['str:snow', 'str:tundra', 'str:taiga'].includes(found.terrain)],
          'the snow line has come down and the height makes it freeze': [10,
            (found, [, , , , altitude]) => found.freezing === true
              && found.latitude > SNOW_LINE_FALLS_FROM && found.latitude <= ICE_FROM
              && altitude < SNOW_LINE_AT_EQUATOR
              && !['str:snow', 'str:tundra', 'str:taiga'].includes(found.terrain)],
          'it is on the snow line and does not freeze': [40, (found, args) =>
            found.freezing === false && snowLines.some((line) => line[4] === args[4])],
          'only the latitude makes it freeze': [10, (found, [, , , , altitude]) =>
            found.freezing === true && found.latitude > ICE_FROM && altitude === -10
            && !['str:snow', 'str:tundra', 'str:taiga'].includes(found.terrain)],
          'there is no terrain to read': [10, (found) => found.throws === 'str:RangeError'],
        }),
      },
    }
  },
}
